//! The Command Palette extension: what makes Dock Clock show up under Settings > Extensions
//! and gives it a settings page there.
//!
//! Command Palette starts this program and asks it for an "extension" object. Microsoft ships
//! helpers for that only for C#, so the handful of objects Command Palette expects are written
//! out here by hand: the extension, its command provider, one settings page and the form on it.
//! The form reads and writes the same settings file the clock watches, so saving the form is
//! all it takes for the clocks to update.

use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::Mutex;

use windows_core::{
    Array, BOOL, Event, GUID, HRESULT, HSTRING, IInspectable, IUnknown, IUnknownImpl, Interface,
    Ref, Result, implement,
};

use crate::cmdpal::*;
use crate::config::{self, Config};
use crate::form;

/// Identifies this extension to Windows. Must match the two places it appears in
/// `package/AppxManifest.xml`.
pub const CLASS_ID: GUID = GUID::from_u128(0xf8fcd90d_80c6_466f_81d7_0bc1d3828a39);

const PROVIDER_ID: &str = "dockclock";
const SETTINGS_PAGE_ID: &str = "dockclock.settings";
const DISPLAY_NAME: &str = "Dock Clock";

const CLSCTX_LOCAL_SERVER: u32 = 0x4;
const REGCLS_MULTIPLEUSE: u32 = 1;
const COINIT_MULTITHREADED: u32 = 0;
const CLASS_E_NOAGGREGATION: HRESULT = HRESULT(0x8004_0110_u32 as i32);

type PropHandler = TypedEventHandler<IInspectable, IPropChangedEventArgs>;
type ItemsHandler = TypedEventHandler<IInspectable, IItemsChangedEventArgs>;

/// Registers the extension with Windows so Command Palette can connect to this process.
/// `on_dispose` runs when Command Palette says it is finished with the extension.
pub fn start(config_path: PathBuf, on_dispose: fn()) -> Result<()> {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;

        let extension: IExtension = Extension {
            provider: Own(Provider::create(config_path)),
            on_dispose,
        }
        .into();
        let factory: IClassFactory = Factory {
            extension: Own(extension),
        }
        .into();

        let mut cookie = 0;
        CoRegisterClassObject(
            &CLASS_ID,
            &factory,
            CLSCTX_LOCAL_SERVER,
            REGCLS_MULTIPLEUSE,
            &mut cookie,
        )
        .ok()?;
        // The registration holds its own reference; keep ours too so nothing is torn down
        // while the process is alive.
        std::mem::forget(factory);
        Ok(())
    }
}

/// Holds one of this file's own objects inside another. Windows may call these objects from any
/// thread, so Rust needs telling that sharing them is fine: each one is either unchanging or
/// guards what it changes.
struct Own<T>(T);
unsafe impl<T> Send for Own<T> {}
unsafe impl<T> Sync for Own<T> {}
impl<T> std::ops::Deref for Own<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

/// "No value", for the optional things Command Palette asks about.
fn none<T>() -> Result<T> {
    Err(windows_core::Error::empty())
}

// ---------------------------------------------------------------------------------------------

#[implement(IClassFactory)]
struct Factory {
    extension: Own<IExtension>,
}

impl IClassFactory_Impl for Factory_Impl {
    fn CreateInstance(
        &self,
        outer: Ref<IUnknown>,
        iid: *const GUID,
        object: *mut *mut c_void,
    ) -> Result<()> {
        if outer.is_some() {
            return Err(CLASS_E_NOAGGREGATION.into());
        }
        // Every request gets the same extension object.
        unsafe { self.extension.query(iid, object).ok() }
    }

    fn LockServer(&self, _lock: BOOL) -> HRESULT {
        HRESULT(0)
    }
}

#[implement(IExtension)]
struct Extension {
    provider: Own<ICommandProvider>,
    on_dispose: fn(),
}

impl IExtension_Impl for Extension_Impl {
    fn GetProvider(&self, provider_type: ProviderType) -> Result<IInspectable> {
        if provider_type == ProviderType::Commands {
            self.provider.cast()
        } else {
            none()
        }
    }

    fn Dispose(&self) -> Result<()> {
        (self.on_dispose)();
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------

#[implement(ICommandProvider, IClosable, INotifyItemsChanged)]
struct Provider {
    icon: Own<IIconInfo>,
    settings: Own<ICommandSettings>,
    settings_command: Own<ICommandItem>,
    page: Own<IContentPage>,
    items_changed: Event<ItemsHandler>,
}

impl Provider {
    fn create(config_path: PathBuf) -> ICommandProvider {
        let icon = icon();
        let page: IContentPage = SettingsPage {
            icon: Own(icon.clone()),
            form: Own(SettingsForm::create(config_path)),
            prop_changed: Event::new(),
            items_changed: Event::new(),
        }
        .into();
        let settings: ICommandSettings = Settings {
            page: Own(page.clone()),
        }
        .into();
        let settings_command: ICommandItem = CommandItem {
            command: Own(page.cast().expect("a page is a command")),
            icon: Own(icon.clone()),
            title: "Dock Clock settings".into(),
            subtitle: "Formats, size, colour, position and extra time zones".into(),
            prop_changed: Event::new(),
        }
        .into();
        Provider {
            icon: Own(icon),
            settings: Own(settings),
            settings_command: Own(settings_command),
            page: Own(page),
            items_changed: Event::new(),
        }
        .into()
    }
}

impl ICommandProvider_Impl for Provider_Impl {
    fn Id(&self) -> Result<HSTRING> {
        Ok(PROVIDER_ID.into())
    }

    fn DisplayName(&self) -> Result<HSTRING> {
        Ok(DISPLAY_NAME.into())
    }

    fn Icon(&self) -> Result<IIconInfo> {
        Ok(self.icon.clone())
    }

    fn Settings(&self) -> Result<ICommandSettings> {
        Ok(self.settings.clone())
    }

    fn Frozen(&self) -> Result<bool> {
        Ok(true)
    }

    fn TopLevelCommands(&self) -> Result<Array<ICommandItem>> {
        Ok(Array::from_slice(&[Some(self.settings_command.clone())]))
    }

    fn FallbackCommands(&self) -> Result<Array<IFallbackCommandItem>> {
        Ok(Array::new())
    }

    fn GetCommand(&self, id: &HSTRING) -> Result<ICommand> {
        if id == SETTINGS_PAGE_ID {
            self.page.cast()
        } else {
            none()
        }
    }

    fn InitializeWithHost(&self, _host: Ref<IExtensionHost>) -> Result<()> {
        Ok(())
    }
}

impl IClosable_Impl for Provider_Impl {
    fn Close(&self) -> Result<()> {
        Ok(())
    }
}

impl INotifyItemsChanged_Impl for Provider_Impl {
    fn ItemsChanged(&self, handler: Ref<ItemsHandler>) -> Result<i64> {
        self.items_changed.add(handler.ok()?)
    }

    fn RemoveItemsChanged(&self, token: i64) -> Result<()> {
        self.items_changed.remove(token);
        Ok(())
    }
}

#[implement(ICommandSettings)]
struct Settings {
    page: Own<IContentPage>,
}

impl ICommandSettings_Impl for Settings_Impl {
    fn SettingsPage(&self) -> Result<IContentPage> {
        Ok(self.page.clone())
    }
}

/// The entry Command Palette lists when you search for "Dock Clock settings".
#[implement(ICommandItem, INotifyPropChanged)]
struct CommandItem {
    command: Own<ICommand>,
    icon: Own<IIconInfo>,
    title: HSTRING,
    subtitle: HSTRING,
    prop_changed: Event<PropHandler>,
}

impl ICommandItem_Impl for CommandItem_Impl {
    fn Command(&self) -> Result<ICommand> {
        Ok(self.command.clone())
    }

    fn MoreCommands(&self) -> Result<Array<IContextItem>> {
        Ok(Array::new())
    }

    fn Icon(&self) -> Result<IIconInfo> {
        Ok(self.icon.clone())
    }

    fn Title(&self) -> Result<HSTRING> {
        Ok(self.title.clone())
    }

    fn Subtitle(&self) -> Result<HSTRING> {
        Ok(self.subtitle.clone())
    }
}

impl INotifyPropChanged_Impl for CommandItem_Impl {
    fn PropChanged(&self, handler: Ref<PropHandler>) -> Result<i64> {
        self.prop_changed.add(handler.ok()?)
    }

    fn RemovePropChanged(&self, token: i64) -> Result<()> {
        self.prop_changed.remove(token);
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------

#[implement(IContentPage, IPage, ICommand, INotifyPropChanged, INotifyItemsChanged)]
struct SettingsPage {
    icon: Own<IIconInfo>,
    form: Own<IContent>,
    prop_changed: Event<PropHandler>,
    items_changed: Event<ItemsHandler>,
}

impl IContentPage_Impl for SettingsPage_Impl {
    fn GetContent(&self) -> Result<Array<IContent>> {
        Ok(Array::from_slice(&[Some(self.form.clone())]))
    }

    fn Details(&self) -> Result<IDetails> {
        none()
    }

    fn Commands(&self) -> Result<Array<IContextItem>> {
        Ok(Array::new())
    }
}

impl IPage_Impl for SettingsPage_Impl {
    fn Title(&self) -> Result<HSTRING> {
        Ok("Dock Clock settings".into())
    }

    fn IsLoading(&self) -> Result<bool> {
        Ok(false)
    }

    fn AccentColor(&self) -> Result<OptionalColor> {
        Ok(OptionalColor::default())
    }
}

impl ICommand_Impl for SettingsPage_Impl {
    fn Name(&self) -> Result<HSTRING> {
        Ok("Open".into())
    }

    fn Id(&self) -> Result<HSTRING> {
        Ok(SETTINGS_PAGE_ID.into())
    }

    fn Icon(&self) -> Result<IIconInfo> {
        Ok(self.icon.clone())
    }
}

impl INotifyPropChanged_Impl for SettingsPage_Impl {
    fn PropChanged(&self, handler: Ref<PropHandler>) -> Result<i64> {
        self.prop_changed.add(handler.ok()?)
    }

    fn RemovePropChanged(&self, token: i64) -> Result<()> {
        self.prop_changed.remove(token);
        Ok(())
    }
}

impl INotifyItemsChanged_Impl for SettingsPage_Impl {
    fn ItemsChanged(&self, handler: Ref<ItemsHandler>) -> Result<i64> {
        self.items_changed.add(handler.ok()?)
    }

    fn RemoveItemsChanged(&self, token: i64) -> Result<()> {
        self.items_changed.remove(token);
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------

/// What the last Save reported, shown at the top of the form.
#[derive(Default)]
struct LastSave {
    saved: bool,
    problems: Vec<String>,
}

#[implement(IFormContent, IContent, INotifyPropChanged)]
struct SettingsForm {
    config_path: PathBuf,
    last: Mutex<LastSave>,
    prop_changed: Event<PropHandler>,
}

impl SettingsForm {
    fn create(config_path: PathBuf) -> IContent {
        let form: IFormContent = SettingsForm {
            config_path,
            last: Mutex::new(LastSave::default()),
            prop_changed: Event::new(),
        }
        .into();
        form.cast().expect("a form is content")
    }

    fn load(&self) -> Config {
        match std::fs::read_to_string(&self.config_path) {
            Ok(text) => config::parse(&text),
            Err(_) => Config::default(),
        }
    }
}

impl SettingsForm_Impl {
    /// Tells Command Palette to draw the form again.
    fn redraw(&self) {
        let sender: Option<IInspectable> = self.to_interface::<IFormContent>().cast().ok();
        let args: IPropChangedEventArgs = PropChangedArgs {
            name: "TemplateJson".into(),
        }
        .into();
        self.prop_changed
            .call(|handler| handler.Invoke(sender.as_ref(), &args));
    }
}

impl IFormContent_Impl for SettingsForm_Impl {
    fn TemplateJson(&self) -> Result<HSTRING> {
        let last = self.last.lock().unwrap_or_else(|e| e.into_inner());
        let card = form::card(
            &self.load(),
            &crate::describe_zone,
            last.saved,
            &last.problems,
        );
        Ok(card.to_string().into())
    }

    fn DataJson(&self) -> Result<HSTRING> {
        Ok("{}".into())
    }

    fn StateJson(&self) -> Result<HSTRING> {
        Ok(HSTRING::new())
    }

    fn SubmitForm(&self, inputs: &HSTRING, data: &HSTRING) -> Result<ICommandResult> {
        let action = serde_json::from_str::<serde_json::Value>(&data.to_string_lossy())
            .ok()
            .and_then(|d| d["action"].as_str().map(str::to_string))
            .unwrap_or_default();

        let (config, mut problems) = if action == "reset" {
            (Config::default(), Vec::new())
        } else {
            let inputs = serde_json::from_str(&inputs.to_string_lossy()).unwrap_or_default();
            form::apply(&inputs, &self.load())
        };

        let mut saved = true;
        if let Some(dir) = self.config_path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Err(error) = std::fs::write(&self.config_path, config::to_text(&config)) {
            saved = false;
            problems.insert(0, format!("Could not save the settings: {error}"));
        }

        let message = if !saved {
            "Dock Clock settings could not be saved"
        } else if problems.is_empty() {
            "Dock Clock settings saved"
        } else {
            "Saved, but some entries were not used. See the top of the form."
        };
        *self.last.lock().unwrap_or_else(|e| e.into_inner()) = LastSave { saved, problems };
        self.redraw();

        let keep_open: ICommandResult = CommandResult {
            kind: CommandResultKind::KeepOpen,
            args: None,
        }
        .into();
        let toast: IToastArgs = ToastArgs {
            message: message.into(),
            result: Own(keep_open),
        }
        .into();
        Ok(CommandResult {
            kind: CommandResultKind::ShowToast,
            args: toast.cast().ok().map(Own),
        }
        .into())
    }
}

impl IContent_Impl for SettingsForm_Impl {}

impl INotifyPropChanged_Impl for SettingsForm_Impl {
    fn PropChanged(&self, handler: Ref<PropHandler>) -> Result<i64> {
        self.prop_changed.add(handler.ok()?)
    }

    fn RemovePropChanged(&self, token: i64) -> Result<()> {
        self.prop_changed.remove(token);
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------
// Small supporting objects

#[implement(IPropChangedEventArgs)]
struct PropChangedArgs {
    name: HSTRING,
}

impl IPropChangedEventArgs_Impl for PropChangedArgs_Impl {
    fn PropertyName(&self) -> Result<HSTRING> {
        Ok(self.name.clone())
    }
}

#[implement(ICommandResult)]
struct CommandResult {
    kind: CommandResultKind,
    args: Option<Own<ICommandResultArgs>>,
}

impl ICommandResult_Impl for CommandResult_Impl {
    fn Kind(&self) -> Result<CommandResultKind> {
        Ok(self.kind)
    }

    fn Args(&self) -> Result<ICommandResultArgs> {
        self.args
            .as_ref()
            .map(|args| args.0.clone())
            .ok_or_else(windows_core::Error::empty)
    }
}

#[implement(IToastArgs, ICommandResultArgs)]
struct ToastArgs {
    message: HSTRING,
    result: Own<ICommandResult>,
}

impl IToastArgs_Impl for ToastArgs_Impl {
    fn Message(&self) -> Result<HSTRING> {
        Ok(self.message.clone())
    }

    fn Result(&self) -> Result<ICommandResult> {
        Ok(self.result.clone())
    }
}

impl ICommandResultArgs_Impl for ToastArgs_Impl {}

/// A clock symbol from the Windows icon font, the same in light and dark themes.
fn icon() -> IIconInfo {
    let data: IIconData = IconData {
        glyph: "\u{E823}".into(),
    }
    .into();
    IconInfo { data: Own(data) }.into()
}

#[implement(IIconInfo)]
struct IconInfo {
    data: Own<IIconData>,
}

impl IIconInfo_Impl for IconInfo_Impl {
    fn Light(&self) -> Result<IIconData> {
        Ok(self.data.clone())
    }

    fn Dark(&self) -> Result<IIconData> {
        Ok(self.data.clone())
    }
}

#[implement(IIconData)]
struct IconData {
    glyph: HSTRING,
}

impl IIconData_Impl for IconData_Impl {
    fn Icon(&self) -> Result<HSTRING> {
        Ok(self.glyph.clone())
    }

    fn Data(&self) -> Result<IRandomAccessStreamReference> {
        none()
    }
}
