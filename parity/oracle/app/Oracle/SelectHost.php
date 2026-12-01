<?php

namespace App\Oracle;

use App\Models\Post;
use App\Models\User;
use Filament\Forms\Components\Select;
use Filament\Forms\Components\TextInput;
use Filament\Schemas\Concerns\InteractsWithSchemas;
use Filament\Schemas\Contracts\HasSchemas;
use Filament\Schemas\Schema;
use Livewire\Component;

/** A select whose options come from a relationship, and a closure that queries the database. */
class SelectHost extends Component implements HasSchemas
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
                Select::make('author_id')->relationship('author', 'name'),
                TextInput::make('title')->visible(fn (): bool => User::query()->count() > 2),
            ])
            ->model(Post::class)
            ->statePath('data');
    }

    public static function seed(): void
    {
        foreach (['Zoe', 'Adam', 'Michi'] as $name) {
            User::query()->create(['name' => $name, 'email' => strtolower($name) . '@example.com', 'password' => 'password']);
        }
    }

    /** @return array<int, array<string, mixed>> */
    public static function steps(): array
    {
        return [['set' => ['data.author_id' => 2]]];
    }

    public function render(): string
    {
        return '<div>{{ $this->form }}</div>';
    }
}
