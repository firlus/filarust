<?php

namespace App\Oracle;

use Filament\Actions\Action;
use Filament\Actions\Concerns\InteractsWithActions;
use Filament\Actions\Contracts\HasActions;
use Filament\Forms\Components\TextInput;
use Filament\Schemas\Concerns\InteractsWithSchemas;
use Filament\Schemas\Contracts\HasSchemas;
use Livewire\Component;

/** An action that opens a modal with a form, validates it and acts on the data. */
class ActionHost extends Component implements HasActions, HasSchemas
{
    use InteractsWithActions;
    use InteractsWithSchemas;

    public ?string $saved = null;

    public function renameAction(): Action
    {
        return Action::make('rename')
            ->schema([
                TextInput::make('name')->required(),
            ])
            ->action(function (array $data): void {
                $this->saved = $data['name'];
            });
    }

    /** @return array<int, array<string, mixed>> */
    public static function steps(): array
    {
        return [
            ['call' => ['mountAction', ['rename']]],
            ['call' => ['callMountedAction', []]],
            ['set' => ['mountedActions.0.data.name' => 'Michi'], 'call' => ['callMountedAction', []]],
        ];
    }

    public function render(): string
    {
        return '<div>{{ $this->renameAction }}<span data-testid="saved">{{ $this->saved }}</span><x-filament-actions::modals /></div>';
    }
}
