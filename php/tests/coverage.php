<?php

declare(strict_types=1);

/**
 * Each C function needs a wrapper call, or a line in php/not-in-this-package.tsv.
 * A header with no function is a failure. A missing function is named.
 */

function fail(string $text): never
{
    fwrite(STDERR, $text . "\n");
    exit(1);
}

/** @return list<string> */
function header_names(string $header): array
{
    $pattern = '/^(?:int32_t|size_t|const char \*)\s*(rm_interp_[A-Za-z0-9_]+)\s*\(/m';
    $count = preg_match_all($pattern, $header, $found);
    if (!is_int($count) || $count < 1) {
        return [];
    }

    return array_values(array_unique($found[1]));
}

/** @param array<string, string> $excluded @return list<string> */
function gaps(string $header, string $wrapper, array $excluded): array
{
    $missing = [];
    foreach (header_names($header) as $name) {
        $call = '->' . $name . '(';
        if (str_contains($wrapper, $call) || isset($excluded[$name])) {
            continue;
        }
        $missing[] = $name;
    }

    return $missing;
}

/** @return array<string, string> */
function exclusions(string $path): array
{
    if (!is_file($path)) {
        return [];
    }
    $out = [];
    $lines = file($path, FILE_IGNORE_NEW_LINES);
    if ($lines === false) {
        fail('cannot read ' . $path);
    }
    foreach ($lines as $line) {
        if ($line === '' || str_starts_with($line, '#')) {
            continue;
        }
        $parts = explode("\t", $line, 2);
        if (count($parts) !== 2 || $parts[0] === '' || $parts[1] === '') {
            fail('bad line in ' . $path . ': ' . $line);
        }
        $out[$parts[0]] = $parts[1];
    }

    return $out;
}

$root = dirname(__DIR__);
$headerPath = $argv[1] ?? dirname($root) . '/capi/include/ricemath_interp.h';
$wrapperPath = $argv[2] ?? $root . '/src/Interp.php';
$tsvPath = $root . '/not-in-this-package.tsv';

$probe = gaps("int32_t rm_interp_not_a_real_call(int32_t code);\n", "<?php\n", []);
if ($probe !== ['rm_interp_not_a_real_call']) {
    fail('coverage self-check did not name rm_interp_not_a_real_call');
}
$kept = gaps(
    "int32_t rm_interp_not_a_real_call(int32_t code);\n",
    "<?php\n",
    ['rm_interp_not_a_real_call' => 'probe'],
);
if ($kept !== []) {
    fail('coverage self-check rejected a tsv reason');
}

$header = file_get_contents($headerPath);
$wrapper = file_get_contents($wrapperPath);
if ($header === false || $wrapper === false) {
    fail('cannot read the header or the wrapper');
}
$names = header_names($header);
if ($names === []) {
    fail('the coverage test found no function in ' . $headerPath);
}
$missing = gaps($header, $wrapper, exclusions($tsvPath));
if ($missing !== []) {
    fail('no PHP call and no line in php/not-in-this-package.tsv: ' . implode(', ', $missing));
}
echo 'coverage ok: ' . count($names) . " functions\n";
