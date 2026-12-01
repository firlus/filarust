//! Actions: buttons that run something on the host, optionally after collecting data in a modal.
//!
//! As in Filament PHP, the browser only ever says "mount the action called X" and "call the
//! mounted action". The host keeps a stack of mounted actions in its state, and each request
//! rebuilds the action from code by name.
//!
//! Unlike PHP, an action's behaviour is not a closure on the action: a closure can't borrow the
//! host mutably across an await. The host implements [`HasActions::call_action`] instead.

use std::future::Future;

use filarust_support::html::{e, label_from};
use laravel::{Result, abort_with};
use livewire::Effects;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::{Component, Livewire, Schema};

const PRIMARY_BUTTON: &str = "fi-ac-btn-action fi-btn fi-size-md fi-color fi-color-primary fi-bg-color-400 \
    hover:fi-bg-color-300 dark:fi-bg-color-600 dark:hover:fi-bg-color-500 fi-text-color-900 \
    hover:fi-text-color-800 dark:fi-text-color-950 dark:hover:fi-text-color-950";

const LOADING_INDICATOR: &str = r#"viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg" aria-hidden="true""#;

/// An action the user has opened and not yet finished, as the host stores it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MountedAction {
    pub name: String,
    #[serde(default)]
    pub arguments: Map<String, Value>,
    #[serde(default)]
    pub context: Map<String, Value>,
    /// The state of the action's form.
    #[serde(default)]
    pub data: Map<String, Value>,
    #[serde(default)]
    pub has_unsaved_changes_alert: bool,
}

/// A button that runs something on its host.
pub struct Action {
    name: String,
    label: Option<String>,
    schema: Vec<Box<dyn Component>>,
}

impl Action {
    pub fn make(name: impl Into<String>) -> Self {
        Self { name: name.into(), label: None, schema: Vec::new() }
    }

    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// The form shown in a modal before the action runs. PHP: `->schema([...])`.
    #[must_use]
    pub fn schema(mut self, components: Vec<Box<dyn Component>>) -> Self {
        self.schema = components;
        self
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    pub fn get_label(&self) -> String {
        self.label.clone().unwrap_or_else(|| label_from(&self.name))
    }

    /// The button that mounts the action.
    pub fn to_html(&self) -> String {
        let mount = e(&format!("mountAction('{}')", self.name));

        format!(
            concat!(
                r#"<button type="button" wire:loading.attr="aria-disabled" wire:loading.class="fi-disabled" class="{class}" wire:click="{mount}">"#,
                r#"<svg {indicator} wire:loading.class.delay.default="fi-loading" wire:target="{mount}" class="fi-icon fi-loading-indicator fi-size-md fi-loading-indicator-default"></svg>"#,
                "{label}</button>",
            ),
            class = PRIMARY_BUTTON,
            mount = mount,
            indicator = LOADING_INDICATOR,
            label = e(&self.get_label()),
        )
    }

    /// The action's form for the mounted action at `index`, bound to that entry's data.
    fn form(self, index: usize) -> Schema {
        Schema::make()
            .key(format!("mountedActionSchema{index}"))
            .components(self.schema)
            .state_path(format!("mountedActions.{index}.data"))
    }
}

/// A Livewire component with actions.
pub trait HasActions: Serialize + Send + Sync {
    /// Every action of the component, rebuilt on each request.
    fn actions(&self) -> Vec<Action>;

    /// The stack of mounted actions; a property of the component named `mountedActions`.
    fn mounted_actions(&self) -> &[MountedAction];

    fn mounted_actions_mut(&mut self) -> &mut Vec<MountedAction>;

    /// What the action called `name` does, given its form's validated data.
    fn call_action(
        &mut self,
        name: &str,
        data: Map<String, Value>,
        effects: &mut Effects,
    ) -> impl Future<Output = Result<()>> + Send;

    /// The action called `name`.
    fn action(&self, name: &str) -> Result<Action> {
        self.actions()
            .into_iter()
            .find(|action| action.name == name)
            .ok_or_else(|| abort_with(404, format!("There is no action called `{name}`.")))
    }
}

/// Runs one of the methods the browser calls for actions, or returns `None` for any other.
/// Call it from the host's `call` before its own methods.
pub async fn handle<H: HasActions>(
    host: &mut H,
    method: &str,
    params: &[Value],
    effects: &mut Effects,
) -> Option<Result<Value>> {
    let result = match method {
        "mountAction" => mount_action(host, params, effects).await,
        "callMountedAction" => call_mounted_action(host, effects).await,
        "unmountAction" => unmount_action(host, effects),
        _ => return None,
    };

    Some(result.map(|()| Value::Null))
}

/// Opens an action. The response carries only the modals, not the whole component.
async fn mount_action<H: HasActions>(host: &mut H, params: &[Value], effects: &mut Effects) -> Result<()> {
    let Some(Value::String(name)) = params.first() else {
        return Err(abort_with(422, "`mountAction` takes the action's name."));
    };
    let action = host.action(name)?;
    let index = host.mounted_actions().len();

    host.mounted_actions_mut().push(MountedAction {
        name: name.clone(),
        data: action.form(index).default_state(),
        has_unsaved_changes_alert: true,
        ..MountedAction::default()
    });

    let modals = modals(host, &Livewire::during_call(effects, host)?).await?;
    effects.set("partials", json!({ "action-modals": modals }));
    sync_modals(effects, Some(index));
    effects.skip_render();

    Ok(())
}

/// Validates the topmost mounted action's form and runs the action.
async fn call_mounted_action<H: HasActions>(host: &mut H, effects: &mut Effects) -> Result<()> {
    let index = host.mounted_actions().len().checked_sub(1).ok_or_else(|| abort_with(422, "No action is mounted."))?;
    let name = host.mounted_actions()[index].name.clone();

    let data = match host.action(&name)?.form(index).get_state(host, effects).await {
        Ok(data) => data,
        Err(error) if livewire::is_validation_failure(&error) => {
            // Only the modal that failed is sent back, with its errors.
            let modal = modal(host, index, &Livewire::during_call(effects, host)?).await?;
            effects.set("partials", json!({ format!("action-modals.{index}"): modal }));
            effects.dispatch("form-validation-error", json!({ "livewireId": effects.id() }));
            effects.skip_render();

            return Err(error);
        }
        Err(error) => return Err(error),
    };

    host.mounted_actions_mut().pop();
    host.call_action(&name, data, effects).await?;
    sync_modals(effects, index.checked_sub(1));

    Ok(())
}

/// Closes the topmost mounted action without running it.
fn unmount_action<H: HasActions>(host: &mut H, effects: &mut Effects) -> Result<()> {
    host.mounted_actions_mut().pop();
    sync_modals(effects, host.mounted_actions().len().checked_sub(1));

    Ok(())
}

/// Tells the browser which modal should now be open.
fn sync_modals(effects: &mut Effects, index: Option<usize>) {
    let params = json!({ "id": effects.id(), "newActionNestingIndex": index, "shouldOverlayParentActions": false });
    effects.dispatch("sync-action-modals", params);
}

/// The container for the component's action modals; put it once in the component's HTML.
/// PHP: `<x-filament-actions::modals />`.
///
/// # Errors
///
/// Fails when a mounted action no longer exists or its form can't be rendered.
pub async fn modals<H: HasActions>(host: &H, livewire: &Livewire) -> Result<String> {
    let x_data = e(&format!("filamentActionModals({{ livewireId: '{}', }})", livewire.id()));
    let mut html = format!(r#"<div wire:partial="action-modals" x-data="{x_data}" style="height: 0">"#);
    for index in 0..host.mounted_actions().len() {
        html.push_str(&modal(host, index, livewire).await?);
    }
    html.push_str("</div>");

    Ok(html)
}

async fn modal<H: HasActions>(host: &H, index: usize, livewire: &Livewire) -> Result<String> {
    let action = host.action(&host.mounted_actions()[index].name)?;
    let name = action.name.clone();
    let heading = action.get_label();
    let form = action.form(index).to_html(livewire).await?;

    Ok(MODAL
        .replace("[[MODAL]]", &e(&format!("fi-{}-action-{index}", livewire.id())))
        .replace("[[ID]]", &e(livewire.id()))
        .replace("[[INDEX]]", &index.to_string())
        .replace("[[NAME]]", &e(&name))
        .replace("[[HEADING]]", &e(&heading))
        .replace("[[PRIMARY]]", PRIMARY_BUTTON)
        .replace("[[INDICATOR]]", LOADING_INDICATOR)
        .replace("[[FORM]]", &form.to_string()))
}

/// The modal of a mounted action, from Filament's `modal` Blade component as an action renders it.
const MODAL: &str = r##"<div wire:partial="action-modals.[[INDEX]]" aria-labelledby="[[MODAL]].heading" aria-modal="true" id="[[MODAL]]" role="dialog" tabindex="-1" x-data="filamentModal({ id: &#039;[[MODAL]]&#039;, isScrollLocked: true, shouldRestoreFocus: false, })" data-fi-modal-id="[[MODAL]]" x-on:close-modal.window="handleCloseEvent($event, &#039;[[MODAL]]&#039;)" x-on:close-modal-quietly.window="handleCloseQuietlyEvent($event, &#039;[[MODAL]]&#039;)" x-on:open-modal.window="handleOpenEvent($event, &#039;[[MODAL]]&#039;)" x-bind:class="{ &#039;fi-modal-open&#039;: isOpen, }" x-cloak x-show="isOpen" class="fi-modal fi-absolute-positioning-context" wire:key="[[ID]].actions.[[NAME]].modal" x-on:modal-closed="if ($event.detail.id === &#039;[[MODAL]]&#039;) $wire.unmountAction(false)">
<div aria-hidden="true" x-show="isOpen" x-transition.duration.300ms.opacity class="fi-modal-close-overlay"></div>
<div tabindex="-1" x-on:click.self="$dispatch(&#039;close-modal&#039;, { id: &#039;[[MODAL]]&#039; })" x-trap.noreturn="isTrapActive" class="fi-modal-window-ctn fi-clickable">
<form x-on:keydown.window.escape="isTopmost() &amp;&amp; $dispatch(&#039;close-modal&#039;, { id: &#039;[[MODAL]]&#039; })" x-show="isWindowVisible" x-transition:enter="fi-transition-enter" x-transition:leave="fi-transition-leave" x-transition:enter-start="fi-transition-enter-start" x-transition:enter-end="fi-transition-enter-end" x-transition:leave-start="fi-transition-leave-start" x-transition:leave-end="fi-transition-leave-end" wire:submit.prevent="callMountedAction" wire:key="[[ID]].modal.[[MODAL]].window" class="fi-modal-window fi-modal-window-has-close-btn fi-modal-window-has-content fi-modal-window-has-footer fi-align-start fi-width-4xl">
<div wire:key="[[ID]].modal.[[MODAL]].header" class="fi-modal-header">
<button class="fi-icon-btn fi-size-md fi-modal-close-btn" title="Close" aria-label="Close" tabindex="-1" type="button" wire:loading.attr="aria-disabled" wire:loading.class="fi-disabled" x-on:click="$dispatch(&#039;close-modal&#039;, { id: &#039;[[MODAL]]&#039; })"><svg class="fi-icon fi-size-lg" xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" stroke-width="1.5" stroke="currentColor" aria-hidden="true" data-slot="icon"><path stroke-linecap="round" stroke-linejoin="round" d="M6 18 18 6M6 6l12 12"/></svg></button>
<div><h2 id="[[MODAL]].heading" class="fi-modal-heading">[[HEADING]]</h2></div>
</div>
<div wire:key="[[ID]].modal.[[MODAL]].content" class="fi-modal-content">[[FORM]]</div>
<div wire:key="[[ID]].modal.[[MODAL]].footer" class="fi-modal-footer fi-align-start">
<div class="fi-modal-footer-actions">
<button x-data="filamentFormButton" x-bind:class="{ &#039;fi-processing&#039;: isProcessing }" x-bind:aria-busy="isProcessing" type="submit" wire:loading.class="fi-disabled" wire:loading.class.delay.default="fi-loading" wire:target="callMountedAction" x-bind:aria-disabled="isProcessing || isLoading || isDisabled" class="[[PRIMARY]]"><svg [[INDICATOR]] class="fi-icon fi-loading-indicator fi-size-md fi-loading-indicator-default"></svg><svg [[INDICATOR]] class="fi-btn-processing-indicator fi-icon fi-loading-indicator fi-size-md fi-loading-indicator-default" x-cloak="x-cloak" x-show="isProcessing"></svg><span x-show="! isProcessing">Submit</span><span x-cloak x-show="isProcessing" x-text="processingMessage"></span></button>
<button type="button" wire:loading.attr="aria-disabled" wire:loading.class="fi-disabled" class="fi-ac-btn-action fi-btn fi-size-md" x-on:click="close()">Cancel</button>
</div>
</div>
</form>
</div>
</div>"##;
