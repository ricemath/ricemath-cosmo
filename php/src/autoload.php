<?php

declare(strict_types=1);

// Load the classes of RiceMath\Cosmo when Composer is not used.
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Cosmo\\';
    if (!str_starts_with($class, $prefix)) {
        return;
    }
    $file = __DIR__ . '/' . substr($class, strlen($prefix)) . '.php';
    if (is_file($file)) {
        require $file;
    }
});
