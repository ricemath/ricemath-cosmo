<?php

declare(strict_types=1);

// Errors: the kind, the field, the reason and the position of the C error detail, the errors
// of the measured calls and recovery after an error.

require __DIR__ . '/common.php';

use RiceMath\Cosmo\Cosmo;
use RiceMath\Cosmo\CosmoException;
use RiceMath\Cosmo\ErrorKind;
use RiceMath\Cosmo\Measured;
use RiceMath\Cosmo\Params;
use RiceMath\Cosmo\ParamsU;
use RiceMath\Cosmo\Uncertain;

/** Run a call and return the exception that it throws, or null. */
function thrown(callable $call): ?CosmoException
{
    try {
        $call();
    } catch (CosmoException $e) {
        return $e;
    }
    return null;
}

$model = Params::flat(70.0, 0.3);

$e = thrown(static fn () => Cosmo::comovingDistance($model, -1.0));
check($e !== null && $e->kind === ErrorKind::InvalidInput, 'a negative redshift is invalid input');
check($e !== null && $e->field === 'z' && trim($e->reason) !== '', 'the error names the field z and a reason');
check($e !== null && $e->argumentPosition === 1 && $e->status === 513, 'the error has the position 1 and status 513');
check($e !== null && str_contains($e->getMessage(), 'field=z'), 'the message names the field');

$e = thrown(static fn () => Cosmo::model(new Params(70.0, 0.3, 0.0, 0.0, 0.0, -1.0, 0.0, 7, 0)));
check($e !== null && $e->kind === ErrorKind::InvalidInput && $e->field === 'kind', 'a bad kind code is invalid input');

$e = thrown(static fn () => Cosmo::haloConcentration('no such key', 1.0e12, 0.0));
check($e !== null && $e->kind === ErrorKind::InvalidInput, 'an unknown halo key is invalid input');

$e = thrown(static fn () => Cosmo::comovingDistanceF32($model, NAN));
check($e !== null && $e->kind === ErrorKind::InvalidInput, 'a NaN float redshift is invalid input');

// Recovery: a failed call changes nothing for the next call.
check(abs(Cosmo::hubbleParameter($model, 0.0) - 70.0) < 1e-12, 'a call works after an error');

$u = ParamsU::flat(new Measured(70.0, 1.0), new Measured(0.3, 0.01));
$e = thrown(static fn () => Uncertain::comovingDistance($u, new Measured(0.5, -1.0)));
check($e !== null && $e->kind === ErrorKind::BadStdDev && $e->field === 'std_dev', 'a negative deviation is BadStdDev');

$good = Uncertain::comovingDistance($u, new Measured(0.5, 0.02));
check($good->note === 0 && $good->noteText === '' && $good->stdDev > 0.0, 'a plain result has no note');
check($good->value === Cosmo::comovingDistance(Params::flat(70.0, 0.3), 0.5), 'the value is the plain result');

$inputs = [70.0, 0.3, 0.0, 0.0, 0.0, -1.0, 0.0, 0.5];
$devs = [1.0, 0.01, 0.0, 0.0, 0.0, 0.0, 0.0, 0.02];
$e = thrown(static fn () => Uncertain::comovingDistancePropagate($model, $inputs, $devs, array_fill(0, 64, 0.0)));
check($e !== null && $e->kind === ErrorKind::BadCorrelation && $e->field === 'corr', 'a bad matrix is BadCorrelation');
$p = Uncertain::comovingDistancePropagate($model, $inputs, $devs);
check(count($p->gradient) === 8 && $p->stdDev > 0.0, 'the propagation gives 8 partial derivatives');

try {
    Uncertain::comovingDistancePropagate($model, $inputs, [1.0]);
    check(false, 'a short deviation array is accepted');
} catch (InvalidArgumentException) {
    check(true, 'a short deviation array is refused');
}

check(ErrorKind::fromStatus(513) === ErrorKind::InvalidInput, 'status 513 is InvalidInput');
check(ErrorKind::fromStatus(0x300 + 9) === ErrorKind::Unavailable, 'kind 9 is Unavailable');
check(ErrorKind::fromStatus(200) === ErrorKind::UnknownError, 'an unknown kind gives UnknownError');
check(Cosmo::errorKind(513) === 1 && Cosmo::statusName(1) !== '', 'the status functions answer');

finish('errors');
