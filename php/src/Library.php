<?php

declare(strict_types=1);

namespace RiceMath\Cosmo;

/** Load the C library once. Order: RICEMATH_COSMO_LIB, then php/lib/, then the system search. */
final class Library
{
    private static ?\FFI $ffi = null;

    /** @var list<string> */
    private static array $tried = [];

    /** Return the FFI object of the C library. */
    public static function ffi(): \FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        if (!extension_loaded('ffi')) {
            throw CosmoException::loadFailure('The PHP extension ffi is not loaded.');
        }
        $declarations = file_get_contents(__DIR__ . '/declarations.h');
        if ($declarations === false) {
            throw CosmoException::loadFailure('Cannot read ' . __DIR__ . '/declarations.h');
        }
        self::$tried = [];
        foreach (self::candidates() as [$label, $path]) {
            try {
                self::$ffi = \FFI::cdef($declarations, $path);
                return self::$ffi;
            } catch (\FFI\Exception $error) {
                self::$tried[] = $label . ' ' . $path . ': ' . $error->getMessage();
            }
        }
        throw CosmoException::loadFailure(
            'The C library ricemath_cosmo_capi did not load. Tried: ' . implode('; ', self::$tried)
            . '. Set RICEMATH_COSMO_LIB to the full path of the library file.'
        );
    }

    /** Return what the last load tried, one text for each try. @return list<string> */
    public static function tried(): array
    {
        return self::$tried;
    }

    /** Return the file name of the library on this platform. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_cosmo_capi.dylib',
            'Windows' => 'ricemath_cosmo_capi.dll',
            default => 'libricemath_cosmo_capi.so',
        };
    }

    /** @return list<array{string, string}> */
    private static function candidates(): array
    {
        $list = [];
        $env = getenv('RICEMATH_COSMO_LIB');
        if (is_string($env) && $env !== '') {
            $list[] = ['RICEMATH_COSMO_LIB', $env];
        }
        $list[] = ['php/lib', dirname(__DIR__) . '/lib/' . self::fileName()];
        $list[] = ['system search', self::fileName()];
        return $list;
    }
}
