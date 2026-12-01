<?php

namespace App\Oracle;

use Filament\Forms\Components\TextInput;
use Filament\Schemas\Components\Utilities\Get;
use Filament\Schemas\Concerns\InteractsWithSchemas;
use Filament\Schemas\Contracts\HasSchemas;
use Filament\Schemas\Schema;
use Livewire\Component;

/** A field whose visibility and label are closures reading another field through `Get`. */
class ClosureHost extends Component implements HasSchemas
{
    use InteractsWithSchemas;

    /** @var array<string, mixed> */
    public ?array $data = [];

    public function mount(): void
    {
        $this->form->fill();
    }

    public function form(Schema $schema): Schema
    {
        return $schema
            ->components([
                TextInput::make('name')->live(),
                TextInput::make('nickname')
                    ->visible(fn (Get $get): bool => filled($get('name')))
                    ->label(fn (Get $get): string => "Nickname for {$get('name')}"),
            ])
            ->statePath('data');
    }

    /** @return array<int, array{set: array<string, mixed>}> */
    public static function steps(): array
    {
        return [['set' => ['data.name' => 'Michi']]];
    }

    public function render(): string
    {
        return '<div>{{ $this->form }}</div>';
    }
}
