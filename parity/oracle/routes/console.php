<?php

use Illuminate\Foundation\Inspiring;
use Illuminate\Support\Facades\Artisan;

Artisan::command('inspire', function () {
    $this->comment(Inspiring::quote());
})->purpose('Display an inspiring quote');

/*
 * Oracle: golden output from real Filament + Livewire for the Rust port to match.
 * Writes ../golden/<Fixture>.json with the first render and the render after each step.
 */
Artisan::command('oracle:dump {fixture?}', function (?string $fixture = null): void {
    $fixtures = $fixture ? [$fixture] : array_map(
        fn (string $path): string => basename($path, '.php'),
        glob(app_path('Oracle/*.php')),
    );

    foreach ($fixtures as $fixture) {
        $class = 'App\\Oracle\\' . $fixture;

        // Every fixture starts from an empty database, so ids are the same on every run.
        Artisan::call('migrate:fresh', ['--force' => true]);
        if (method_exists($class, 'seed')) {
            $class::seed();
        }
        $component = Livewire\Livewire::test($class);
        $renders = [['step' => null, 'html' => $component->html(), 'data' => $component->instance()->data ?? null, 'errors' => [], 'state' => $component->snapshot['data'], 'effects' => $component->effects, 'memo' => $component->snapshot['memo']]];

        foreach ($class::steps() as $step) {
            foreach ($step['set'] ?? [] as $path => $value) {
                $component->set($path, $value);
            }
            if (isset($step['call'])) {
                [$method, $parameters] = is_array($step['call']) ? $step['call'] : [$step['call'], []];
                $component->call($method, ...$parameters);
            }
            $renders[] = [
                'step' => $step,
                'html' => $component->html(),
                'data' => $component->instance()->data ?? null,
                'errors' => $component->errors()->toArray(),
                'state' => $component->snapshot['data'],
                'effects' => $component->effects,
                'memo' => $component->snapshot['memo'],
            ];
        }

        $golden = [
            'fixture' => $fixture,
            'name' => $component->instance()->getName(),
            'id' => $component->id(),
            'filament' => Composer\InstalledVersions::getPrettyVersion('filament/filament'),
            'livewire' => Composer\InstalledVersions::getPrettyVersion('livewire/livewire'),
            'renders' => $renders,
        ];

        $path = base_path("../golden/{$fixture}.json");
        File::ensureDirectoryExists(dirname($path));
        File::put($path, json_encode($golden, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE) . "\n");
        $this->line("wrote parity/golden/{$fixture}.json");
    }
})->purpose('Dump golden HTML for oracle fixtures');
