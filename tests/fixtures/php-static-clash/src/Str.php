<?php

declare(strict_types=1);

namespace Acme\Clash;

final class Str
{
    public static function length(string $s): int
    {
        return strlen($s);
    }
}
