<?php

declare(strict_types=1);

function fail(string $text): never
{
    fwrite(STDERR, $text . "\n");
    exit(1);
}

$root = dirname(__DIR__);
$pagePath = $argv[1] ?? $root . '/README.md';
$examplePath = $argv[2] ?? $root . '/examples/example.php';
$page = file_get_contents($pagePath);
$example = file_get_contents($examplePath);
if ($page === false || $example === false) {
    fail('cannot read the page or the example');
}
if (str_contains($page, '<!-- package: in preparation -->')) {
    fail('the page still says the package is in preparation');
}
if (!str_contains($page, '## Release notes')) {
    fail('the page has no Release notes section');
}
if (!preg_match('/^<!-- expected output of php\/examples\/example\.php -->$/m', $page)) {
    fail('the page has no expected output of the example');
}
if (!preg_match('/```php\n(.*?)```/s', $page, $fence)) {
    fail('the page has no PHP example');
}
$shown = trim($fence[1]);
$stored = trim($example);
if ($shown !== $stored) {
    fail('php/examples/example.php differs from the example on the page');
}
if (!preg_match('/^<!-- gen:table -->\n\| Function \|/m', $page)) {
    fail('the page has no function table');
}
echo "page ok\n";
