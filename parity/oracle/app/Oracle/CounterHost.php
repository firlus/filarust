<?php

namespace App\Oracle;

use Livewire\Component;

/** A plain Livewire component, to record the wire protocol without Filament in the way. */
class CounterHost extends Component
{
    public int $count = 0;

    /** @var array<int, int> */
    public array $history = [];

    /** @var array<string, mixed> */
    public array $settings = ['step' => 1, 'labels' => ['up' => '+']];

    public function increment(int $by = 1): int
    {
        $this->history[] = $this->count;
        $this->count += $by;

        return $this->count;
    }

    public function announce(): void
    {
        $this->dispatch('counted', count: $this->count);
    }

    /** @return array<int, array<string, mixed>> */
    public static function steps(): array
    {
        return [
            ['call' => ['increment', []]],
            ['call' => ['increment', [5]]],
            ['set' => ['count' => 40, 'settings.labels.up' => 'more']],
            ['call' => ['announce', []]],
        ];
    }

    public function render(): string
    {
        return '<div><button wire:click="increment">+</button><span>Count: {{ $count }}</span></div>';
    }
}
