<?php

declare(strict_types=1);

// Helpers that the test programs share. A test ends with finish(), which exits 1 on a failure.

error_reporting(E_ALL);
set_error_handler(static function (int $level, string $message, string $file, int $line): bool {
    fwrite(STDERR, "PHP diagnostic ($level): $message in $file:$line\n");
    $GLOBALS['failures'][] = "diagnostic: $message";
    return true;
});

require __DIR__ . '/../src/autoload.php';

$GLOBALS['failures'] = [];
$GLOBALS['checks'] = 0;

/** Record one check. */
function check(bool $condition, string $message): void
{
    $GLOBALS['checks']++;
    if (!$condition) {
        $GLOBALS['failures'][] = $message;
        if (count($GLOBALS['failures']) <= 20) {
            fwrite(STDERR, "FAIL: $message\n");
        }
    }
}

/** Print the result of a test and exit 1 when a check failed. */
function finish(string $name, string $note = ''): never
{
    $failed = count($GLOBALS['failures']);
    $line = $name . ': ' . $GLOBALS['checks'] . ' checks, ' . $failed . ' failed';
    echo $line . ($note === '' ? '' : ' ' . $note) . "\n";
    exit($failed === 0 ? 0 : 1);
}

/** Return the root of the repository. */
function repoRoot(): string
{
    return dirname(__DIR__, 2);
}

/** Return the text of a header file without comments. */
function headerText(string $name): string
{
    $text = file_get_contents(repoRoot() . '/capi/include/' . $name);
    return preg_replace('~/\*.*?\*/~s', '', (string) $text) ?? '';
}

/** Return the names of the functions that the C headers declare. @return list<string> */
function headerFunctions(): array
{
    $names = [];
    foreach (['ricemath_cosmo.h', 'ricemath_cosmo_uncertain.h'] as $file) {
        preg_match_all('/(?:int32_t|size_t|const char \*)\s*(rm_cosmo_\w+)\(/', headerText($file), $m);
        array_push($names, ...$m[1]);
    }
    return array_values(array_unique($names));
}
