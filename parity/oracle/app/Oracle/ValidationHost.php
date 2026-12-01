<?php

namespace App\Oracle;

use Filament\Forms\Components\TextInput;
use Filament\Schemas\Concerns\InteractsWithSchemas;
use Filament\Schemas\Contracts\HasSchemas;
use Filament\Schemas\Schema;
use Livewire\Component;

/** Saving validates the form: a required field left empty and an invalid email address. */
class ValidationHost extends Component implements HasSchemas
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
                TextInput::make('title')->required()->maxLength(5),
                TextInput::make('email')->email(),
            ])
            ->statePath('data');
    }

    public function save(): void
    {
        $this->form->getState();
    }

    /** @return array<int, array<string, mixed>> */
    public static function steps(): array
    {
        return [
            ['set' => ['data.email' => 'not-an-email'], 'call' => 'save'],
            ['set' => ['data.title' => 'Too long', 'data.email' => 'a@example.com'], 'call' => 'save'],
            ['set' => ['data.title' => 'Fine'], 'call' => 'save'],
        ];
    }

    public function render(): string
    {
        return '<div>{{ $this->form }}</div>';
    }
}
