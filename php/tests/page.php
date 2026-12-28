<?php

declare(strict_types=1);

// Page: php/README.md has the parts that the task asks for, a line in the table for each
// function of the C headers, and a complete example that runs and gives the shown output.

require __DIR__ . '/common.php';

$page = (string) file_get_contents(repoRoot() . '/php/README.md');

check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says that the package is in preparation');
foreach (['## Install', '## Complete example', '## Release notes', '<!-- functions:begin -->', '<!-- functions:end -->'] as $part) {
    check(str_contains($page, $part), "the page has no part $part");
}
foreach (['Maven Central', 'Packagist', 'NuGet', 'composer require ricemath/'] as $text) {
    check(!str_contains($page, $text), "the page must not say: $text");
}

// One table line for each function of the headers (the functions of the settings block and
// the other functions that the package does not wrap are named in not-in-this-package.tsv).
$skip = [];
foreach (file(repoRoot() . '/php/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
    $skip[explode("\t", $line)[0]] = true;
}
$bases = [];
foreach (headerFunctions() as $name) {
    if (isset($skip[$name])) {
        continue;
    }
    $base = preg_replace('/(_f32_u|_u|_propagate_f32|_propagate|_f32)$/', '', substr($name, strlen('rm_cosmo_')));
    $bases[$base] = true;
    if (preg_match('/bulk|batch/', $name)) {
        check(str_contains($page, $name) || str_contains($page, $base), "the page does not show the call $name");
    }
}
check($bases !== [], 'the headers give no function');
foreach (array_keys($bases) as $base) {
    check(str_contains($page, '| `' . $base . '` |'), "the table of the page has no line for $base");
}

// The complete example runs and gives the output of the page.
check(preg_match('/## Complete example.*?```php\n(.*?)```.*?Output:\n\n```text\n(.*?)```/s', $page, $m) === 1, 'no example and output on the page');
$dir = repoRoot() . '/target/php/page-example';
if (!is_dir($dir . '/vendor')) {
    mkdir($dir . '/vendor', 0777, true);
}
file_put_contents($dir . '/vendor/autoload.php', '<?php require ' . var_export(repoRoot() . '/php/src/autoload.php', true) . ";\n");
file_put_contents($dir . '/example.php', $m[1] ?? '');
$proc = proc_open(
    [PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=-1', '-d', 'display_errors=1', $dir . '/example.php'],
    [1 => ['pipe', 'w'], 2 => ['pipe', 'w']],
    $pipes,
    $dir,
);
$stdout = stream_get_contents($pipes[1]);
$stderr = stream_get_contents($pipes[2]);
$status = proc_close($proc);
check($status === 0 && $stderr === '', "the example failed (status $status): $stderr$stdout");
check($stdout === ($m[2] ?? null), "the output of the example differs from the page:\n$stdout");

finish('page');
