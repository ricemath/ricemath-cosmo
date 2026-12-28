<?php

declare(strict_types=1);

// Coverage: each function of the C headers has a call in the wrapper or a line with a reason
// in php/not-in-this-package.tsv. The names come from the headers when the test runs.

require __DIR__ . '/common.php';

/**
 * Return the names that have no call and no reason.
 *
 * @param list<string> $names
 * @param array<string, string> $reasons
 * @return list<string>
 */
function missing(array $names, string $wrapperSource, array $reasons): array
{
    $list = [];
    foreach ($names as $name) {
        if (!str_contains($wrapperSource, "'" . $name . "'") && !isset($reasons[$name])) {
            $list[] = $name;
        }
    }
    return $list;
}

$names = headerFunctions();
check($names !== [], 'the headers give no function name');

$source = '';
foreach (glob(__DIR__ . '/../src/*.php') ?: [] as $file) {
    $source .= file_get_contents($file);
}
$reasons = [];
foreach (file(__DIR__ . '/../not-in-this-package.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
    $parts = explode("\t", $line);
    check(count($parts) === 2 && trim($parts[1]) !== '', "bad line in not-in-this-package.tsv: $line");
    $reasons[$parts[0]] = $parts[1] ?? '';
}
foreach (missing($names, $source, $reasons) as $name) {
    check(false, "no PHP call and no line in not-in-this-package.tsv for $name");
}
foreach (array_keys($reasons) as $name) {
    check(in_array($name, $names, true), "not-in-this-package.tsv names $name, which is not in the headers");
    check(!str_contains($source, "'" . $name . "'"), "$name has a call and a line in not-in-this-package.tsv");
}

// The check itself must fail on a function with no call and no reason, and name it.
$gap = missing([...$names, 'rm_cosmo_invented_bulk_call'], $source, $reasons);
check($gap === ['rm_cosmo_invented_bulk_call'], 'the coverage check does not name a missing function');

$wrapped = count($names) - count($reasons);
finish('coverage', "($wrapped functions wrapped, " . count($reasons) . ' with a reason)');
