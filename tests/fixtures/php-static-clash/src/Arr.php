<?php

declare(strict_types=1);

namespace Acme\Clash;

final class Arr
{
    public static function length(string $s): int
    {
        return count(array_filter(explode(' ', $s), static fn (string $w): bool => $w !== ''));
    }
}
