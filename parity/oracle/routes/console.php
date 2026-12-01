<?php

use Illuminate\Foundation\Inspiring;
use Illuminate\Support\Facades\Artisan;

Artisan::command('inspire', function () {
    $this->comment(Inspiring::quote());
})->purpose('Display an inspiring quote');

/*
 * Oracle: golden output from real Filament + Livewire for the Rust port to match.
 * Prints JSON with the first render, and the request payload and response of one update.
 */
Artisan::command('oracle:dump {fixture}', function (string $fixture): void {
    $class = 'App\\Oracle\\' . $fixture;
    $mounted = Livewire\Livewire::test($class);
    $initial = ['html' => $mounted->html(), 'snapshot' => $mounted->snapshot];
    $updated = $mounted->set('data.title', 'Hello')->call('save');

    $this->line(json_encode([
        'fixture' => $fixture,
        'filament' => Composer\InstalledVersions::getPrettyVersion('filament/filament'),
        'livewire' => Composer\InstalledVersions::getPrettyVersion('livewire/livewire'),
        'initial' => $initial,
        'afterSetAndSave' => ['html' => $updated->html(), 'snapshot' => $updated->snapshot, 'effects' => $updated->effects],
    ], JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE));
})->purpose('Dump golden HTML and Livewire snapshots for an oracle fixture');
