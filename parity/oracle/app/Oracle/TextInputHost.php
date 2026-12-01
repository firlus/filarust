<?php

namespace App\Oracle;

use Filament\Forms\Components\TextInput;
use Filament\Schemas\Concerns\InteractsWithSchemas;
use Filament\Schemas\Contracts\HasSchemas;
use Filament\Schemas\Schema;
use Livewire\Component;

/** First oracle fixture: one required text input bound to `data.title`. */
class TextInputHost extends Component implements HasSchemas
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
                TextInput::make('title')->required()->maxLength(255),
            ])
            ->statePath('data');
    }

    /** @return array<int, array{set: array<string, mixed>}> */
    public static function steps(): array
    {
        return [['set' => ['data.title' => 'Hello']]];
    }

    public function render(): string
    {
        return '<div>{{ $this->form }}</div>';
    }
}
