<?php

declare(strict_types=1);

require_once dirname(__DIR__) . '/src/Interp.php';

use RiceMath\Interp\Interp;
use RiceMath\Interp\InterpException;

function fail(string $text): never
{
    fwrite(STDERR, $text . "\n");
    exit(1);
}

$missing = '/nonexistent/libricemath_interp_capi.so';
putenv('RICEMATH_INTERP_LIB=' . $missing);

try {
    Interp::version();
    fail('the library loaded');
} catch (InterpException $ex) {
    $text = $ex->getMessage();
    foreach (['RICEMATH_INTERP_LIB', $missing, 'php/lib', 'system search', 'Tried'] as $need) {
        if (!str_contains($text, $need)) {
            fail('the exception does not name ' . $need . ': ' . $text);
        }
    }
}
echo "loader ok\n";
