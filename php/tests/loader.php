<?php

declare(strict_types=1);

// Loader: the order RICEMATH_COSMO_LIB, php/lib, system search; the error names what was tried.

require __DIR__ . '/common.php';

use RiceMath\Cosmo\Library;

/** Run PHP code in a new process with one environment variable. @return array{int, string} */
function child(string $code, string $lib): array
{
    $env = array_merge(getenv(), ['RICEMATH_COSMO_LIB' => $lib]);
    $cmd = [PHP_BINARY, '-d', 'ffi.enable=1', '-r', $code];
    $proc = proc_open($cmd, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, $env);
    $out = stream_get_contents($pipes[1]) . stream_get_contents($pipes[2]);
    return [proc_close($proc), $out];
}

$good = getenv('RICEMATH_COSMO_LIB');
$method = new ReflectionMethod(Library::class, 'candidates');
putenv('RICEMATH_COSMO_LIB=/somewhere/lib.so');
$labels = array_map(static fn (array $c): string => $c[0], $method->invoke(null));
check($labels === ['RICEMATH_COSMO_LIB', 'php/lib', 'system search'], 'order of the loader: ' . implode(',', $labels));
putenv('RICEMATH_COSMO_LIB');
$labels = array_map(static fn (array $c): string => $c[0], $method->invoke(null));
check($labels === ['php/lib', 'system search'], 'with no variable the loader starts at php/lib');

$prefix = 'require ' . var_export(repoRoot() . '/php/src/autoload.php', true) . ';';
$bad = '/nonexistent/folder/libnone.so';
$code = $prefix . 'try { RiceMath\Cosmo\Library::ffi(); echo "LOADED"; }'
    . ' catch (RiceMath\Cosmo\CosmoException $e) { echo $e->kind->name, " ", $e->getMessage(); }';
[, $out] = child($code, $bad);
check(str_contains($out, $bad), 'the message names the file of RICEMATH_COSMO_LIB: ' . $out);
check(str_contains($out, 'php/lib') && str_contains($out, 'system search') || str_contains($out, 'LOADED'), 'the message names the other tries');
check(str_starts_with($out, 'LoadFailure ') || $out === 'LOADED', 'the kind is LoadFailure');

check(is_string($good) && is_file($good), 'the test needs RICEMATH_COSMO_LIB set to the built library');
[$status, $out] = child($prefix . 'echo RiceMath\Cosmo\Cosmo::version();', (string) $good);
check($status === 0 && $out !== '', 'the library of RICEMATH_COSMO_LIB loads: ' . $out);

finish('loader');
