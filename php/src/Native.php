<?php

declare(strict_types=1);

namespace RiceMath\Cosmo;

/** Call the C library. The generated classes Cosmo and Uncertain use only this class. */
final class Native
{
    /** Call a function with a real result. $real is 'double' or 'float'. */
    public static function real(string $fn, string $real, array $args): float
    {
        $ffi = Library::ffi();
        $out = $ffi->new($real);
        self::run($ffi, $fn, $real, $args, $out);
        return (float) $out->cdata;
    }

    /** Call a function whose result is the model values. */
    public static function model(string $fn, string $real, Params $params): ModelValues
    {
        $ffi = Library::ffi();
        $out = $ffi->new($real === 'float' ? 'rm_cosmo_model_values_f32' : 'rm_cosmo_model_values');
        self::run($ffi, $fn, $real, [$params], $out);
        return ModelValues::read($out);
    }

    /** Call a function whose result is a model (the named parameter sets). */
    public static function params(string $fn, array $args): Params
    {
        $ffi = Library::ffi();
        $out = $ffi->new('rm_cosmo_params');
        self::run($ffi, $fn, 'double', $args, $out);
        return Params::read($out);
    }

    /** Call a function with measured inputs. */
    public static function measured(string $fn, string $real, array $args): MeasuredOut
    {
        $ffi = Library::ffi();
        $out = $ffi->new($real === 'float' ? 'rm_measured_out_f32' : 'rm_measured_out');
        self::run($ffi, $fn, $real, $args, $out);
        return new MeasuredOut(
            (float) $out->value,
            (float) $out->std_dev,
            (int) $out->note,
            self::noteText((int) $out->note),
        );
    }

    /**
     * Call a _propagate function. $params gives kind and dark_energy, or is null when the
     * function has no model. $corr is a row-major n by n matrix, or null.
     *
     * @param list<float> $value
     * @param list<float> $stdDev
     * @param list<float>|null $corr
     */
    public static function propagate(
        string $fn,
        string $real,
        ?Params $params,
        array $value,
        array $stdDev,
        ?array $corr,
    ): Propagated {
        $n = count($value);
        if (count($stdDev) !== $n || ($corr !== null && count($corr) !== $n * $n)) {
            $text = 'value and stdDev need the same length n, and corr needs n * n numbers.';
            throw new \InvalidArgumentException($text);
        }
        $ffi = Library::ffi();
        $values = self::array($ffi, $real, $value);
        $devs = self::array($ffi, $real, $stdDev);
        $matrix = $corr === null ? null : self::array($ffi, $real, $corr);
        $outValue = $ffi->new($real);
        $outDev = $ffi->new($real);
        $outNote = $ffi->new('int32_t');
        $grad = $ffi->new($real . '[' . max($n, 1) . ']');
        $detail = $ffi->new('rm_cosmo_error_detail');
        $keep = [];
        $args = $params === null ? [] : [self::convert($ffi, $real, $params, $keep)];
        $status = $ffi->$fn(
            ...$args,
            ...[
                $values,
                $devs,
                $matrix,
                \FFI::addr($outValue),
                \FFI::addr($outDev),
                \FFI::addr($outNote),
                $grad,
                \FFI::addr($detail),
            ],
        );
        if ($status !== 0) {
            throw CosmoException::fromDetail($status, $detail);
        }
        $gradient = [];
        for ($i = 0; $i < $n; $i++) {
            $gradient[] = (float) $grad[$i];
        }
        $note = (int) $outNote->cdata;
        return new Propagated((float) $outValue->cdata, (float) $outDev->cdata, $note, self::noteText($note), $gradient);
    }

    /** Call a function that has no status and no detail. $kind is 'string' or 'int'. */
    public static function util(string $fn, array $args, string $kind): string|int
    {
        $result = Library::ffi()->$fn(...$args);
        return $kind === 'string' ? (string) $result : (int) $result;
    }

    /** Return the static text of a note code. */
    public static function noteText(int $note): string
    {
        return $note === 0 ? '' : (string) Library::ffi()->rm_cosmo_note_text($note);
    }

    /** @param list<float> $numbers */
    private static function array(\FFI $ffi, string $real, array $numbers): \FFI\CData
    {
        $c = $ffi->new($real . '[' . max(count($numbers), 1) . ']');
        foreach (array_values($numbers) as $i => $number) {
            $c[$i] = $number;
        }
        return $c;
    }

    /** @param list<\FFI\CData> $keep the owners of the memory that a pointer argument uses */
    private static function convert(\FFI $ffi, string $real, mixed $arg, array &$keep): mixed
    {
        $suffix = $real === 'float' ? '_f32' : '';
        if ($arg instanceof Params) {
            $c = $ffi->new('rm_cosmo_params' . $suffix);
            $arg->fill($c);
            $keep[] = $c;
            return \FFI::addr($c);
        }
        if ($arg instanceof ParamsU) {
            $c = $ffi->new('rm_cosmo_params' . $suffix . '_u');
            $arg->fill($c);
            $keep[] = $c;
            return \FFI::addr($c);
        }
        if ($arg instanceof Measured) {
            $c = $ffi->new('rm_measured' . $suffix);
            $c->value = $arg->value;
            $c->std_dev = $arg->stdDev;
            return $c;
        }
        return $arg;
    }

    /** @param list<mixed> $args */
    private static function run(\FFI $ffi, string $fn, string $real, array $args, \FFI\CData $out): void
    {
        $detail = $ffi->new('rm_cosmo_error_detail');
        $converted = [];
        $keep = [];
        foreach ($args as $arg) {
            $converted[] = self::convert($ffi, $real, $arg, $keep);
        }
        $status = $ffi->$fn(...$converted, ...[\FFI::addr($out), \FFI::addr($detail)]);
        if ($status !== 0) {
            throw CosmoException::fromDetail($status, $detail);
        }
    }
}
