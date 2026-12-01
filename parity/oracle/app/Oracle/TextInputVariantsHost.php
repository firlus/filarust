<?php

namespace App\Oracle;

use Filament\Forms\Components\TextInput;
use Filament\Schemas\Concerns\InteractsWithSchemas;
use Filament\Schemas\Contracts\HasSchemas;
use Filament\Schemas\Schema;
use Livewire\Component;

/** One text input per setting that changes the rendered input element. */
class TextInputVariantsHost extends Component implements HasSchemas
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
                TextInput::make('amount')->numeric()->minValue(1)->maxValue(99.5),
                TextInput::make('quantity')->integer(),
                TextInput::make('secret')->password(),
                TextInput::make('phone')->tel(),
                TextInput::make('website')->url(),
                TextInput::make('query')->type('search')->placeholder('Search...'),
                TextInput::make('code')->minLength(2)->maxLength(8),
            ])
            ->statePath('data');
    }

    /** @return array<int, array<string, mixed>> */
    public static function steps(): array
    {
        return [];
    }

    public function render(): string
    {
        return '<div>{{ $this->form }}</div>';
    }
}
