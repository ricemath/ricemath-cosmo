<?php

declare(strict_types=1);

// Replay: the oracle tables of tests/fixtures/ (the data of the Java ReplayTest) in double and
// in float, with the same tolerances, and the direct C results of target/php/reference.tsv
// (the data of the Java NativeReferenceTest), bit for bit.

require __DIR__ . '/common.php';

use RiceMath\Cosmo\Cosmo;
use RiceMath\Cosmo\CosmoException;
use RiceMath\Cosmo\ErrorKind;
use RiceMath\Cosmo\Params;

/** Read a number of a table; '-' is 0. */
function real(string $text): float
{
    return match ($text) {
        '-' => 0.0,
        'nan' => NAN,
        'inf' => INF,
        '-inf' => -INF,
        default => (float) $text,
    };
}

/** Return the number rounded to a float, as a double. */
function f32(float $x): float
{
    $unpacked = unpack('f', pack('f', $x));
    return (float) $unpacked[1];
}

/** Return the rows of a table of tests/fixtures/, without the comments and the header line. */
function rows(string $file): array
{
    $lines = file(repoRoot() . '/tests/fixtures/' . $file, FILE_IGNORE_NEW_LINES) ?: [];
    $lines = array_values(array_filter($lines, static fn (string $s): bool => $s !== '' && $s[0] !== '#'));
    return array_map(static fn (string $s): array => explode("\t", $s), array_slice($lines, 1));
}

/** Convert a snake_case name to the name of a method. */
function camel(string $name): string
{
    $parts = explode('_', $name);
    return $parts[0] . implode('', array_map('ucfirst', array_slice($parts, 1)));
}

/** Call the function of a table with a model and the inputs. */
function callFn(string $name, Params $model, bool $single, array $values): mixed
{
    $method = camel($name) . ($single ? 'F32' : '');
    return Cosmo::$method($model, ...$values);
}

/** Check that a value is within a bound of the oracle. */
function close(float $value, float $oracle, float $bound, string $context): void
{
    check(is_finite($value) && abs($value - $oracle) <= $bound, "$context: $value vs $oracle bound $bound");
}

/** Replay the models of a table. @return array<string, Params> */
function models(bool $single): array
{
    $models = [];
    $eps = $single ? 2.0 ** -23 : 2.0 ** -52;
    $round = static fn (float $x): float => $single ? f32($x) : $x;
    foreach (rows($single ? 'models_f32.tsv' : 'models.tsv') as $r) {
        $de = match ($r[7]) {
            'lambda' => 0,
            'w' => 1,
            default => 2,
        };
        $kind = $r[1] === 'flat' ? 0 : 1;
        $p = new Params(real($r[2]), real($r[3]), real($r[4]), real($r[5]), real($r[6]), real($r[8]), real($r[9]), $kind, $de);
        try {
            $m = callFn('model', $p, $single, []);
            check($r[17] === '-', "Bad model accepted: $r[0]");
            $v = [$m->ogamma0, $m->onu0, $m->ode0, $m->ok0];
            check($m->flat === ($kind === 0) && $m->h0 === $round(real($r[2])) && $m->om0 === $round(real($r[3])), $r[0]);
            for ($i = 0; $i < 4; $i++) {
                $scale = $i < 2 ? real($r[10 + $i]) : 1 + real($r[3]) + $v[0] + $v[1] + ($i === 3 ? $v[2] : 0);
                close($v[$i], real($r[10 + $i]), real($r[14]) * $eps * $scale, $r[0]);
            }
            $models[$r[0]] = $p;
        } catch (CosmoException $e) {
            check($r[17] !== '-' && $e->kind === ErrorKind::InvalidInput && $e->field === $r[17] && trim($e->reason) !== '', $r[0] . ' ' . $e->getMessage());
        }
    }
    return $models;
}

/** Replay the forward and inverse tables. @return array{int, array<string, bool>} */
function replay(bool $single): array
{
    $suffix = $single ? '_f32' : '';
    $eps = $single ? 2.0 ** -23 : 2.0 ** -52;
    $models = models($single);
    $count = 0;
    $names = [];
    foreach (['values', 'inverse'] as $file) {
        $inverse = $file === 'inverse';
        foreach (rows($file . $suffix . '.tsv') as $r) {
            $oracle = $r[$inverse ? 3 : 4];
            $scale = real($r[$inverse ? 5 : 6]);
            $bound = real($r[$inverse ? 6 : 7]) * $eps * $scale;
            $inputs = $inverse || $r[2] !== '-' ? [real($r[2])] : [];
            if (!$inverse && $r[3] !== '-') {
                $inputs = [real($r[2]), real($r[3])];
            }
            $names[$r[0]] = true;
            try {
                $value = callFn($r[0], $models[$r[1]], $single, $inputs);
                check($oracle !== '-', "Expected NoValue: $r[0] $r[1]");
                close($value, real($oracle), $bound, "$file$suffix $r[0] $r[1]");
                if (!$inverse && $r[8] !== '-') {
                    close($value, real($r[8]), $bound + abs(real($r[8]) - real($oracle)), "scipy $r[0]");
                }
            } catch (CosmoException $e) {
                check($oracle === '-' && $e->kind === ErrorKind::NoValue, "Unexpected error $r[0] $r[1] " . $e->getMessage());
            }
            $count++;
        }
    }
    return [$count, $names];
}

/** Read a number written by C with printf %a, for example 0x1.8p+3. */
function hexFloat(string $text): float
{
    if (!preg_match('/^(-?)0x([0-9a-f]+)(?:\.([0-9a-f]*))?p([+-]\d+)$/', $text, $m)) {
        return real($text);
    }
    $fraction = $m[3] ?? '';
    $mantissa = (float) hexdec($m[2] . $fraction);
    $value = $mantissa * 2.0 ** ((int) $m[4] - 4 * strlen($fraction));
    return $m[1] === '-' ? -$value : $value;
}

/** Compare the functions without oracle tables with the direct C results, bit for bit. */
function reference(): array
{
    $path = getenv('RICEMATH_PHP_REFERENCE') ?: repoRoot() . '/target/php/reference.tsv';
    $lines = is_file($path) ? file($path, FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) : false;
    check($lines !== false && $lines !== [], "no direct C reference rows in $path");
    $names = [];
    foreach ($lines ?: [] as $row) {
        $f = explode("\t", $row);
        $single = $f[1] === 'f32';
        $radiation = str_ends_with($f[0], 'horizon');
        $model = $radiation ? new Params(67.5, 0.31, 0.0, 2.725, 3.046, -1.0, 0.0, 0, 0) : Params::flat(70.0, 0.3);
        $input = match ($f[0]) {
            'sound_horizon' => [0.05, 1100.0],
            'particle_horizon' => [1100.0],
            'comoving_volume_between' => [0.5, 2.0],
            default => [1.0],
        };
        $value = callFn($f[0], $model, $single, $input);
        check(pack('d', $value) === pack('d', hexFloat($f[2])), "C and PHP bits differ: $row PHP=$value");
        $names[$f[0]] = true;
    }
    return $names;
}

[$doubles, $namesD] = replay(false);
[$floats, $namesF] = replay(true);
$direct = reference();

// A function with no replay data is named here with the reason. It is not a failure.
$replayed = $namesD + $namesF + $direct + ['model' => true];
$none = [];
foreach (headerFunctions() as $fn) {
    $base = substr($fn, strlen('rm_cosmo_'));
    if (!preg_match('/(_f32|_u|_propagate|_f32_u|_propagate_f32)$/', $base) && !isset($replayed[$base]) && !str_starts_with($base, 'settings_')) {
        $none[] = $base;
    }
}
echo 'no replay data (no row in tests/fixtures/ and none in the direct C reference): ' . implode(', ', $none) . "\n";
finish('replay', "($doubles double rows, $floats float rows, " . count($direct) . ' direct C functions)');
