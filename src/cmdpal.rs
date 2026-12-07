#[inline]
pub unsafe fn CoInitializeEx(pvreserved: Option<LPVOID>, dwcoinit: DWORD) -> windows_core::HRESULT {
    windows_core::link!("ole32.dll" "system" fn CoInitializeEx(pvreserved : LPVOID, dwcoinit : DWORD) -> windows_core::HRESULT);
    unsafe { CoInitializeEx(pvreserved.unwrap_or(core::mem::zeroed()) as _, dwcoinit) }
}
#[inline]
pub unsafe fn CoRegisterClassObject<P1>(
    rclsid: *const IID,
    punk: P1,
    dwclscontext: DWORD,
    flags: DWORD,
    lpdwregister: LPDWORD,
) -> windows_core::HRESULT
where
    P1: windows_core::Param<LPUNKNOWN>,
{
    windows_core::link!("ole32.dll" "system" fn CoRegisterClassObject(rclsid : *const IID, punk : *mut core::ffi::c_void, dwclscontext : DWORD, flags : DWORD, lpdwregister : LPDWORD) -> windows_core::HRESULT);
    unsafe {
        CoRegisterClassObject(
            rclsid,
            punk.param().abi(),
            dwclscontext,
            flags,
            lpdwregister as _,
        )
    }
}
#[inline]
pub unsafe fn CoRevokeClassObject(dwregister: DWORD) -> windows_core::HRESULT {
    windows_core::link!("ole32.dll" "system" fn CoRevokeClassObject(dwregister : DWORD) -> windows_core::HRESULT);
    unsafe { CoRevokeClassObject(dwregister) }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Color {
    pub R: u8,
    pub G: u8,
    pub B: u8,
    pub A: u8,
}
impl windows_core::imp::TypeKind for Color {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for Color {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"struct(Microsoft.CommandPalette.Extensions.Color;u1;u1;u1;u1)",
    );
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.CommandPalette.Extensions.Color");
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct CommandResultKind(pub i32);
impl CommandResultKind {
    pub const Dismiss: Self = Self(0);
    pub const GoHome: Self = Self(1);
    pub const GoBack: Self = Self(2);
    pub const Hide: Self = Self(3);
    pub const KeepOpen: Self = Self(4);
    pub const GoToPage: Self = Self(5);
    pub const ShowToast: Self = Self(6);
    pub const Confirm: Self = Self(7);
}
impl windows_core::imp::TypeKind for CommandResultKind {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for CommandResultKind {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.CommandPalette.Extensions.CommandResultKind;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.CommandPalette.Extensions.CommandResultKind",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ContentSize(pub i32);
impl ContentSize {
    pub const Small: Self = Self(0);
    pub const Medium: Self = Self(1);
    pub const Large: Self = Self(2);
}
impl windows_core::imp::TypeKind for ContentSize {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ContentSize {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.CommandPalette.Extensions.ContentSize;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.CommandPalette.Extensions.ContentSize",
    );
}
pub type DWORD = u32;
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct FontFamily(pub i32);
impl FontFamily {
    pub const UserInterface: Self = Self(0);
    pub const Monospace: Self = Self(1);
}
impl windows_core::imp::TypeKind for FontFamily {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for FontFamily {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.CommandPalette.Extensions.FontFamily;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.CommandPalette.Extensions.FontFamily",
    );
}
windows_core::imp::define_interface!(
    IClassFactory,
    IClassFactory_Vtbl,
    0x00000001_0000_0000_c000_000000000046
);
windows_core::imp::interface_hierarchy!(IClassFactory, windows_core::IUnknown);
impl IClassFactory {
    pub unsafe fn CreateInstance<P0, T>(&self, punkouter: P0) -> windows_core::Result<T>
    where
        P0: windows_core::Param<windows_core::IUnknown>,
        T: windows_core::Interface,
    {
        let mut result__ = core::ptr::null_mut();
        unsafe {
            (windows_core::Interface::vtable(self).CreateInstance)(
                windows_core::Interface::as_raw(self),
                punkouter.param().abi(),
                &T::IID,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub unsafe fn LockServer(&self, flock: bool) -> windows_core::HRESULT {
        unsafe {
            (windows_core::Interface::vtable(self).LockServer)(
                windows_core::Interface::as_raw(self),
                flock.into(),
            )
        }
    }
}
#[repr(C)]
pub struct IClassFactory_Vtbl {
    pub base__: windows_core::IUnknown_Vtbl,
    pub CreateInstance: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *const IID,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub LockServer: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        windows_core::BOOL,
    ) -> windows_core::HRESULT,
}
pub trait IClassFactory_Impl: windows_core::IUnknownImpl {
    fn CreateInstance(
        &self,
        punkouter: windows_core::Ref<windows_core::IUnknown>,
        riid: *const IID,
        ppvobject: *mut *mut core::ffi::c_void,
    ) -> windows_core::Result<()>;
    fn LockServer(&self, flock: windows_core::BOOL) -> windows_core::HRESULT;
}
impl IClassFactory_Vtbl {
    pub const fn new<Identity: IClassFactory_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn CreateInstance<
            Identity: IClassFactory_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            punkouter: *mut core::ffi::c_void,
            riid: *const IID,
            ppvobject: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IClassFactory_Impl::CreateInstance(
                    this,
                    core::mem::transmute_copy(&punkouter),
                    core::mem::transmute_copy(&riid),
                    core::mem::transmute_copy(&ppvobject),
                )
                .into()
            }
        }
        unsafe extern "system" fn LockServer<Identity: IClassFactory_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            flock: windows_core::BOOL,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IClassFactory_Impl::LockServer(this, core::mem::transmute_copy(&flock))
            }
        }
        Self {
            base__: windows_core::IUnknown_Vtbl::new::<Identity, OFFSET>(),
            CreateInstance: CreateInstance::<Identity, OFFSET>,
            LockServer: LockServer::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IClassFactory as windows_core::Interface>::IID
    }
}
impl windows_core::RuntimeName for IClassFactory {}
windows_core::imp::define_winrt_interface!(
    IClosable,
    IClosable_Vtbl,
    0x30d5a829_7fa4_4026_83bb_d75bae4ea99e,
    b"Windows.Foundation.IClosable"
);
windows_core::imp::interface_hierarchy!(
    IClosable,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IClosable {
    pub fn Close(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Close)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
}
impl windows_core::RuntimeName for IClosable {
    const NAME: &'static str = "Windows.Foundation.IClosable";
}
pub trait IClosable_Impl: windows_core::IUnknownImpl {
    fn Close(&self) -> windows_core::Result<()>;
}
impl IClosable_Vtbl {
    pub const fn new<Identity: IClosable_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Close<Identity: IClosable_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IClosable_Impl::Close(this).into()
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Close: Close::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IClosable as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IClosable_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Close: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICommand,
    ICommand_Vtbl,
    0x6dff9c8d_930f_518d_a8ad_85b869642eae,
    b"Microsoft.CommandPalette.Extensions.ICommand"
);
windows_core::imp::interface_hierarchy!(
    ICommand,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(ICommand, INotifyPropChanged);
impl ICommand {
    pub fn Name(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Name)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Id(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Id)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Icon(&self) -> windows_core::Result<IIconInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Icon)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for ICommand {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.ICommand";
}
pub trait ICommand_Impl: INotifyPropChanged_Impl {
    fn Name(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn Id(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn Icon(&self) -> windows_core::Result<IIconInfo>;
}
impl ICommand_Vtbl {
    pub const fn new<Identity: ICommand_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Name<Identity: ICommand_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommand_Impl::Name(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Id<Identity: ICommand_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommand_Impl::Id(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Icon<Identity: ICommand_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommand_Impl::Icon(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Name: Name::<Identity, OFFSET>,
            Id: Id::<Identity, OFFSET>,
            Icon: Icon::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<ICommand as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct ICommand_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Name: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Id: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Icon: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICommandContextItem,
    ICommandContextItem_Vtbl,
    0xf470783d_ce7c_52fe_9b6c_899294ec6e1e,
    b"Microsoft.CommandPalette.Extensions.ICommandContextItem"
);
windows_core::imp::interface_hierarchy!(
    ICommandContextItem,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    ICommandContextItem,
    ICommandItem,
    IContextItem,
    INotifyPropChanged
);
impl ICommandContextItem {
    pub fn IsCritical(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsCritical)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn RequestedShortcut(&self) -> windows_core::Result<KeyChord> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RequestedShortcut)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Command(&self) -> windows_core::Result<ICommand> {
        let this = &windows_core::Interface::cast::<ICommandItem>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Command)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn MoreCommands(&self) -> windows_core::Result<windows_core::Array<IContextItem>> {
        let this = &windows_core::Interface::cast::<ICommandItem>(self)?;
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(this).MoreCommands)(
                windows_core::Interface::as_raw(this),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<IContextItem>::from_raw_parts(result__.cast(), result_size__)
            })
        }
    }
    pub fn Icon(&self) -> windows_core::Result<IIconInfo> {
        let this = &windows_core::Interface::cast::<ICommandItem>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Icon)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Title(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommandItem>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Title)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Subtitle(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommandItem>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Subtitle)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for ICommandContextItem {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.ICommandContextItem";
}
pub trait ICommandContextItem_Impl:
    ICommandItem_Impl + IContextItem_Impl + INotifyPropChanged_Impl
{
    fn IsCritical(&self) -> windows_core::Result<bool>;
    fn RequestedShortcut(&self) -> windows_core::Result<KeyChord>;
}
impl ICommandContextItem_Vtbl {
    pub const fn new<Identity: ICommandContextItem_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn IsCritical<
            Identity: ICommandContextItem_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut bool,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommandContextItem_Impl::IsCritical(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn RequestedShortcut<
            Identity: ICommandContextItem_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut KeyChord,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommandContextItem_Impl::RequestedShortcut(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            IsCritical: IsCritical::<Identity, OFFSET>,
            RequestedShortcut: RequestedShortcut::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<ICommandContextItem as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct ICommandContextItem_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsCritical:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub RequestedShortcut:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut KeyChord) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICommandItem,
    ICommandItem_Vtbl,
    0x42800e8e_d48a_59df_810d_6e82bf1837fa,
    b"Microsoft.CommandPalette.Extensions.ICommandItem"
);
windows_core::imp::interface_hierarchy!(
    ICommandItem,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(ICommandItem, INotifyPropChanged);
impl ICommandItem {
    pub fn Command(&self) -> windows_core::Result<ICommand> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Command)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn MoreCommands(&self) -> windows_core::Result<windows_core::Array<IContextItem>> {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).MoreCommands)(
                windows_core::Interface::as_raw(self),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<IContextItem>::from_raw_parts(result__.cast(), result_size__)
            })
        }
    }
    pub fn Icon(&self) -> windows_core::Result<IIconInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Icon)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Title(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Title)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Subtitle(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Subtitle)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for ICommandItem {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.ICommandItem";
}
pub trait ICommandItem_Impl: INotifyPropChanged_Impl {
    fn Command(&self) -> windows_core::Result<ICommand>;
    fn MoreCommands(&self) -> windows_core::Result<windows_core::Array<IContextItem>>;
    fn Icon(&self) -> windows_core::Result<IIconInfo>;
    fn Title(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn Subtitle(&self) -> windows_core::Result<windows_core::HSTRING>;
}
impl ICommandItem_Vtbl {
    pub const fn new<Identity: ICommandItem_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Command<Identity: ICommandItem_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommandItem_Impl::Command(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn MoreCommands<Identity: ICommandItem_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result_size__: *mut u32,
            result__: *mut *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommandItem_Impl::MoreCommands(this) {
                    Ok(ok__) => {
                        let (ok_data__, ok_data_len__) = ok__.into_abi();
                        result__.write(ok_data__.cast());
                        result_size__.write(ok_data_len__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        result_size__.write(0);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Icon<Identity: ICommandItem_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommandItem_Impl::Icon(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Title<Identity: ICommandItem_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommandItem_Impl::Title(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Subtitle<Identity: ICommandItem_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommandItem_Impl::Subtitle(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Command: Command::<Identity, OFFSET>,
            MoreCommands: MoreCommands::<Identity, OFFSET>,
            Icon: Icon::<Identity, OFFSET>,
            Title: Title::<Identity, OFFSET>,
            Subtitle: Subtitle::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<ICommandItem as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct ICommandItem_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Command: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub MoreCommands: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Icon: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Title: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Subtitle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICommandParameterRun,
    ICommandParameterRun_Vtbl,
    0xaf46f896_f556_58d6_bb60_a68f37e38e43,
    b"Microsoft.CommandPalette.Extensions.ICommandParameterRun"
);
windows_core::imp::interface_hierarchy!(
    ICommandParameterRun,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    ICommandParameterRun,
    INotifyPropChanged,
    IParameterRun,
    IParameterValueRun
);
impl ICommandParameterRun {
    pub fn DisplayText(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DisplayText)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn GetSelectValueCommand(&self, hosthwnd: u64) -> windows_core::Result<ICommand> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetSelectValueCommand)(
                windows_core::Interface::as_raw(self),
                hosthwnd,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Icon(&self) -> windows_core::Result<IIconInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Icon)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
    pub fn PlaceholderText(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<IParameterValueRun>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).PlaceholderText)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn NeedsValue(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IParameterValueRun>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).NeedsValue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeName for ICommandParameterRun {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.ICommandParameterRun";
}
pub trait ICommandParameterRun_Impl:
    INotifyPropChanged_Impl + IParameterRun_Impl + IParameterValueRun_Impl
{
    fn DisplayText(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn GetSelectValueCommand(&self, hostHwnd: u64) -> windows_core::Result<ICommand>;
    fn Icon(&self) -> windows_core::Result<IIconInfo>;
}
impl ICommandParameterRun_Vtbl {
    pub const fn new<Identity: ICommandParameterRun_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn DisplayText<
            Identity: ICommandParameterRun_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommandParameterRun_Impl::DisplayText(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn GetSelectValueCommand<
            Identity: ICommandParameterRun_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            hosthwnd: u64,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommandParameterRun_Impl::GetSelectValueCommand(this, hosthwnd) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Icon<Identity: ICommandParameterRun_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommandParameterRun_Impl::Icon(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            DisplayText: DisplayText::<Identity, OFFSET>,
            GetSelectValueCommand: GetSelectValueCommand::<Identity, OFFSET>,
            Icon: Icon::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<ICommandParameterRun as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct ICommandParameterRun_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub DisplayText: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetSelectValueCommand: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        u64,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Icon: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICommandProvider,
    ICommandProvider_Vtbl,
    0x59aad2e7_347a_5a94_b576_69bda7cbecc5,
    b"Microsoft.CommandPalette.Extensions.ICommandProvider"
);
windows_core::imp::interface_hierarchy!(
    ICommandProvider,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(ICommandProvider, IClosable, INotifyItemsChanged);
impl ICommandProvider {
    pub fn Id(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Id)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn DisplayName(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DisplayName)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Icon(&self) -> windows_core::Result<IIconInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Icon)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Settings(&self) -> windows_core::Result<ICommandSettings> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Settings)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Frozen(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Frozen)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn TopLevelCommands(&self) -> windows_core::Result<windows_core::Array<ICommandItem>> {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).TopLevelCommands)(
                windows_core::Interface::as_raw(self),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<ICommandItem>::from_raw_parts(result__.cast(), result_size__)
            })
        }
    }
    pub fn FallbackCommands(
        &self,
    ) -> windows_core::Result<windows_core::Array<IFallbackCommandItem>> {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).FallbackCommands)(
                windows_core::Interface::as_raw(self),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<IFallbackCommandItem>::from_raw_parts(
                    result__.cast(),
                    result_size__,
                )
            })
        }
    }
    pub fn GetCommand(&self, id: &windows_core::HSTRING) -> windows_core::Result<ICommand> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetCommand)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(id),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn InitializeWithHost<P0>(&self, host: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<IExtensionHost>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).InitializeWithHost)(
                windows_core::Interface::as_raw(self),
                host.param().abi(),
            )
            .ok()
        }
    }
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IClosable>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    pub fn ItemsChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IItemsChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyItemsChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IItemsChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).ItemsChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveItemsChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for ICommandProvider {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.ICommandProvider";
}
pub trait ICommandProvider_Impl: IClosable_Impl + INotifyItemsChanged_Impl {
    fn Id(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn DisplayName(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn Icon(&self) -> windows_core::Result<IIconInfo>;
    fn Settings(&self) -> windows_core::Result<ICommandSettings>;
    fn Frozen(&self) -> windows_core::Result<bool>;
    fn TopLevelCommands(&self) -> windows_core::Result<windows_core::Array<ICommandItem>>;
    fn FallbackCommands(&self) -> windows_core::Result<windows_core::Array<IFallbackCommandItem>>;
    fn GetCommand(&self, id: &windows_core::HSTRING) -> windows_core::Result<ICommand>;
    fn InitializeWithHost(
        &self,
        host: windows_core::Ref<IExtensionHost>,
    ) -> windows_core::Result<()>;
}
impl ICommandProvider_Vtbl {
    pub const fn new<Identity: ICommandProvider_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Id<Identity: ICommandProvider_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommandProvider_Impl::Id(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn DisplayName<
            Identity: ICommandProvider_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommandProvider_Impl::DisplayName(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Icon<Identity: ICommandProvider_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommandProvider_Impl::Icon(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Settings<Identity: ICommandProvider_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommandProvider_Impl::Settings(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Frozen<Identity: ICommandProvider_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut bool,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommandProvider_Impl::Frozen(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn TopLevelCommands<
            Identity: ICommandProvider_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result_size__: *mut u32,
            result__: *mut *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommandProvider_Impl::TopLevelCommands(this) {
                    Ok(ok__) => {
                        let (ok_data__, ok_data_len__) = ok__.into_abi();
                        result__.write(ok_data__.cast());
                        result_size__.write(ok_data_len__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        result_size__.write(0);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn FallbackCommands<
            Identity: ICommandProvider_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result_size__: *mut u32,
            result__: *mut *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommandProvider_Impl::FallbackCommands(this) {
                    Ok(ok__) => {
                        let (ok_data__, ok_data_len__) = ok__.into_abi();
                        result__.write(ok_data__.cast());
                        result_size__.write(ok_data_len__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        result_size__.write(0);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn GetCommand<
            Identity: ICommandProvider_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            id: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommandProvider_Impl::GetCommand(this, &*(&raw const id).cast()) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn InitializeWithHost<
            Identity: ICommandProvider_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            host: *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                ICommandProvider_Impl::InitializeWithHost(this, core::mem::transmute_copy(&host))
                    .into()
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Id: Id::<Identity, OFFSET>,
            DisplayName: DisplayName::<Identity, OFFSET>,
            Icon: Icon::<Identity, OFFSET>,
            Settings: Settings::<Identity, OFFSET>,
            Frozen: Frozen::<Identity, OFFSET>,
            TopLevelCommands: TopLevelCommands::<Identity, OFFSET>,
            FallbackCommands: FallbackCommands::<Identity, OFFSET>,
            GetCommand: GetCommand::<Identity, OFFSET>,
            InitializeWithHost: InitializeWithHost::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<ICommandProvider as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct ICommandProvider_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Id: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DisplayName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Icon: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Settings: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Frozen:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub TopLevelCommands: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub FallbackCommands: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetCommand: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub InitializeWithHost: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICommandProvider2,
    ICommandProvider2_Vtbl,
    0xcc965e1c_1b49_5ab7_8abf_0a59c36a5e19,
    b"Microsoft.CommandPalette.Extensions.ICommandProvider2"
);
windows_core::imp::interface_hierarchy!(
    ICommandProvider2,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    ICommandProvider2,
    IClosable,
    ICommandProvider,
    INotifyItemsChanged
);
impl ICommandProvider2 {
    pub fn GetApiExtensionStubs(
        &self,
    ) -> windows_core::Result<windows_core::Array<windows_core::IInspectable>> {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).GetApiExtensionStubs)(
                windows_core::Interface::as_raw(self),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<windows_core::IInspectable>::from_raw_parts(
                    result__.cast(),
                    result_size__,
                )
            })
        }
    }
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IClosable>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    pub fn Id(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Id)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn DisplayName(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DisplayName)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Icon(&self) -> windows_core::Result<IIconInfo> {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Icon)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Settings(&self) -> windows_core::Result<ICommandSettings> {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Settings)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Frozen(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Frozen)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn TopLevelCommands(&self) -> windows_core::Result<windows_core::Array<ICommandItem>> {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(this).TopLevelCommands)(
                windows_core::Interface::as_raw(this),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<ICommandItem>::from_raw_parts(result__.cast(), result_size__)
            })
        }
    }
    pub fn FallbackCommands(
        &self,
    ) -> windows_core::Result<windows_core::Array<IFallbackCommandItem>> {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(this).FallbackCommands)(
                windows_core::Interface::as_raw(this),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<IFallbackCommandItem>::from_raw_parts(
                    result__.cast(),
                    result_size__,
                )
            })
        }
    }
    pub fn GetCommand(&self, id: &windows_core::HSTRING) -> windows_core::Result<ICommand> {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetCommand)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(id),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn InitializeWithHost<P0>(&self, host: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<IExtensionHost>,
    {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).InitializeWithHost)(
                windows_core::Interface::as_raw(this),
                host.param().abi(),
            )
            .ok()
        }
    }
    pub fn ItemsChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IItemsChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyItemsChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IItemsChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).ItemsChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveItemsChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for ICommandProvider2 {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.ICommandProvider2";
}
pub trait ICommandProvider2_Impl:
    IClosable_Impl + ICommandProvider_Impl + INotifyItemsChanged_Impl
{
    fn GetApiExtensionStubs(
        &self,
    ) -> windows_core::Result<windows_core::Array<windows_core::IInspectable>>;
}
impl ICommandProvider2_Vtbl {
    pub const fn new<Identity: ICommandProvider2_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn GetApiExtensionStubs<
            Identity: ICommandProvider2_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result_size__: *mut u32,
            result__: *mut *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommandProvider2_Impl::GetApiExtensionStubs(this) {
                    Ok(ok__) => {
                        let (ok_data__, ok_data_len__) = ok__.into_abi();
                        result__.write(ok_data__.cast());
                        result_size__.write(ok_data_len__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        result_size__.write(0);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            GetApiExtensionStubs: GetApiExtensionStubs::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<ICommandProvider2 as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct ICommandProvider2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetApiExtensionStubs: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICommandProvider3,
    ICommandProvider3_Vtbl,
    0x142f7267_7de9_50a2_96a8_690a0b485d5b,
    b"Microsoft.CommandPalette.Extensions.ICommandProvider3"
);
windows_core::imp::interface_hierarchy!(
    ICommandProvider3,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    ICommandProvider3,
    IClosable,
    ICommandProvider,
    ICommandProvider2,
    INotifyItemsChanged
);
impl ICommandProvider3 {
    pub fn GetDockBands(&self) -> windows_core::Result<windows_core::Array<ICommandItem>> {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).GetDockBands)(
                windows_core::Interface::as_raw(self),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<ICommandItem>::from_raw_parts(result__.cast(), result_size__)
            })
        }
    }
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IClosable>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    pub fn Id(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Id)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn DisplayName(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DisplayName)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Icon(&self) -> windows_core::Result<IIconInfo> {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Icon)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Settings(&self) -> windows_core::Result<ICommandSettings> {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Settings)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Frozen(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Frozen)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn TopLevelCommands(&self) -> windows_core::Result<windows_core::Array<ICommandItem>> {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(this).TopLevelCommands)(
                windows_core::Interface::as_raw(this),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<ICommandItem>::from_raw_parts(result__.cast(), result_size__)
            })
        }
    }
    pub fn FallbackCommands(
        &self,
    ) -> windows_core::Result<windows_core::Array<IFallbackCommandItem>> {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(this).FallbackCommands)(
                windows_core::Interface::as_raw(this),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<IFallbackCommandItem>::from_raw_parts(
                    result__.cast(),
                    result_size__,
                )
            })
        }
    }
    pub fn GetCommand(&self, id: &windows_core::HSTRING) -> windows_core::Result<ICommand> {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetCommand)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(id),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn InitializeWithHost<P0>(&self, host: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<IExtensionHost>,
    {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).InitializeWithHost)(
                windows_core::Interface::as_raw(this),
                host.param().abi(),
            )
            .ok()
        }
    }
    pub fn GetApiExtensionStubs(
        &self,
    ) -> windows_core::Result<windows_core::Array<windows_core::IInspectable>> {
        let this = &windows_core::Interface::cast::<ICommandProvider2>(self)?;
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(this).GetApiExtensionStubs)(
                windows_core::Interface::as_raw(this),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<windows_core::IInspectable>::from_raw_parts(
                    result__.cast(),
                    result_size__,
                )
            })
        }
    }
    pub fn ItemsChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IItemsChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyItemsChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IItemsChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).ItemsChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveItemsChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for ICommandProvider3 {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.ICommandProvider3";
}
pub trait ICommandProvider3_Impl:
    IClosable_Impl + ICommandProvider_Impl + ICommandProvider2_Impl + INotifyItemsChanged_Impl
{
    fn GetDockBands(&self) -> windows_core::Result<windows_core::Array<ICommandItem>>;
}
impl ICommandProvider3_Vtbl {
    pub const fn new<Identity: ICommandProvider3_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn GetDockBands<
            Identity: ICommandProvider3_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result_size__: *mut u32,
            result__: *mut *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommandProvider3_Impl::GetDockBands(this) {
                    Ok(ok__) => {
                        let (ok_data__, ok_data_len__) = ok__.into_abi();
                        result__.write(ok_data__.cast());
                        result_size__.write(ok_data_len__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        result_size__.write(0);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            GetDockBands: GetDockBands::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<ICommandProvider3 as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct ICommandProvider3_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetDockBands: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICommandProvider4,
    ICommandProvider4_Vtbl,
    0xce8ff55a_0bdf_5033_8f6d_9f00518dd0b4,
    b"Microsoft.CommandPalette.Extensions.ICommandProvider4"
);
windows_core::imp::interface_hierarchy!(
    ICommandProvider4,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    ICommandProvider4,
    IClosable,
    ICommandProvider,
    ICommandProvider2,
    ICommandProvider3,
    INotifyItemsChanged
);
impl ICommandProvider4 {
    pub fn GetCommandItem(&self, id: &windows_core::HSTRING) -> windows_core::Result<ICommandItem> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetCommandItem)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(id),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Close(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IClosable>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).Close)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    pub fn Id(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Id)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn DisplayName(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DisplayName)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Icon(&self) -> windows_core::Result<IIconInfo> {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Icon)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Settings(&self) -> windows_core::Result<ICommandSettings> {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Settings)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Frozen(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Frozen)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn TopLevelCommands(&self) -> windows_core::Result<windows_core::Array<ICommandItem>> {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(this).TopLevelCommands)(
                windows_core::Interface::as_raw(this),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<ICommandItem>::from_raw_parts(result__.cast(), result_size__)
            })
        }
    }
    pub fn FallbackCommands(
        &self,
    ) -> windows_core::Result<windows_core::Array<IFallbackCommandItem>> {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(this).FallbackCommands)(
                windows_core::Interface::as_raw(this),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<IFallbackCommandItem>::from_raw_parts(
                    result__.cast(),
                    result_size__,
                )
            })
        }
    }
    pub fn GetCommand(&self, id: &windows_core::HSTRING) -> windows_core::Result<ICommand> {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GetCommand)(
                windows_core::Interface::as_raw(this),
                core::mem::transmute_copy(id),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn InitializeWithHost<P0>(&self, host: P0) -> windows_core::Result<()>
    where
        P0: windows_core::Param<IExtensionHost>,
    {
        let this = &windows_core::Interface::cast::<ICommandProvider>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).InitializeWithHost)(
                windows_core::Interface::as_raw(this),
                host.param().abi(),
            )
            .ok()
        }
    }
    pub fn GetApiExtensionStubs(
        &self,
    ) -> windows_core::Result<windows_core::Array<windows_core::IInspectable>> {
        let this = &windows_core::Interface::cast::<ICommandProvider2>(self)?;
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(this).GetApiExtensionStubs)(
                windows_core::Interface::as_raw(this),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<windows_core::IInspectable>::from_raw_parts(
                    result__.cast(),
                    result_size__,
                )
            })
        }
    }
    pub fn GetDockBands(&self) -> windows_core::Result<windows_core::Array<ICommandItem>> {
        let this = &windows_core::Interface::cast::<ICommandProvider3>(self)?;
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(this).GetDockBands)(
                windows_core::Interface::as_raw(this),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<ICommandItem>::from_raw_parts(result__.cast(), result_size__)
            })
        }
    }
    pub fn ItemsChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IItemsChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyItemsChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IItemsChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).ItemsChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveItemsChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for ICommandProvider4 {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.ICommandProvider4";
}
pub trait ICommandProvider4_Impl:
    IClosable_Impl
    + ICommandProvider_Impl
    + ICommandProvider2_Impl
    + ICommandProvider3_Impl
    + INotifyItemsChanged_Impl
{
    fn GetCommandItem(&self, id: &windows_core::HSTRING) -> windows_core::Result<ICommandItem>;
}
impl ICommandProvider4_Vtbl {
    pub const fn new<Identity: ICommandProvider4_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn GetCommandItem<
            Identity: ICommandProvider4_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            id: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommandProvider4_Impl::GetCommandItem(this, &*(&raw const id).cast()) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            GetCommandItem: GetCommandItem::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<ICommandProvider4 as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct ICommandProvider4_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetCommandItem: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICommandResult,
    ICommandResult_Vtbl,
    0xedd5f9d0_eea0_51e3_a3b9_b6ee73e57d91,
    b"Microsoft.CommandPalette.Extensions.ICommandResult"
);
windows_core::imp::interface_hierarchy!(
    ICommandResult,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ICommandResult {
    pub fn Kind(&self) -> windows_core::Result<CommandResultKind> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Kind)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Args(&self) -> windows_core::Result<ICommandResultArgs> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Args)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeName for ICommandResult {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.ICommandResult";
}
pub trait ICommandResult_Impl: windows_core::IUnknownImpl {
    fn Kind(&self) -> windows_core::Result<CommandResultKind>;
    fn Args(&self) -> windows_core::Result<ICommandResultArgs>;
}
impl ICommandResult_Vtbl {
    pub const fn new<Identity: ICommandResult_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Kind<Identity: ICommandResult_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut CommandResultKind,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommandResult_Impl::Kind(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Args<Identity: ICommandResult_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommandResult_Impl::Args(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Kind: Kind::<Identity, OFFSET>,
            Args: Args::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<ICommandResult as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct ICommandResult_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Kind: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut CommandResultKind,
    ) -> windows_core::HRESULT,
    pub Args: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ICommandResultArgs,
    ICommandResultArgs_Vtbl,
    0xf9d6423b_bd5e_44bb_a204_2f5c77a72396,
    b"Microsoft.CommandPalette.Extensions.ICommandResultArgs"
);
windows_core::imp::interface_hierarchy!(
    ICommandResultArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeName for ICommandResultArgs {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.ICommandResultArgs";
}
pub trait ICommandResultArgs_Impl: windows_core::IUnknownImpl {}
impl ICommandResultArgs_Vtbl {
    pub const fn new<Identity: ICommandResultArgs_Impl, const OFFSET: isize>() -> Self {
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<ICommandResultArgs as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct ICommandResultArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ICommandSettings,
    ICommandSettings_Vtbl,
    0xf1a5bc67_9267_5de8_afbe_742ec201754a,
    b"Microsoft.CommandPalette.Extensions.ICommandSettings"
);
windows_core::imp::interface_hierarchy!(
    ICommandSettings,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ICommandSettings {
    pub fn SettingsPage(&self) -> windows_core::Result<IContentPage> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SettingsPage)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeName for ICommandSettings {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.ICommandSettings";
}
pub trait ICommandSettings_Impl: windows_core::IUnknownImpl {
    fn SettingsPage(&self) -> windows_core::Result<IContentPage>;
}
impl ICommandSettings_Vtbl {
    pub const fn new<Identity: ICommandSettings_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn SettingsPage<
            Identity: ICommandSettings_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ICommandSettings_Impl::SettingsPage(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            SettingsPage: SettingsPage::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<ICommandSettings as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct ICommandSettings_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SettingsPage: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IConfirmationArgs,
    IConfirmationArgs_Vtbl,
    0xddeaa3a3_02b8_58e2_98fd_69c50d49469f,
    b"Microsoft.CommandPalette.Extensions.IConfirmationArgs"
);
windows_core::imp::interface_hierarchy!(
    IConfirmationArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IConfirmationArgs, ICommandResultArgs);
impl IConfirmationArgs {
    pub fn Title(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Title)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Description(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Description)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn PrimaryCommand(&self) -> windows_core::Result<ICommand> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PrimaryCommand)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn IsPrimaryCommandCritical(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsPrimaryCommandCritical)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeName for IConfirmationArgs {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IConfirmationArgs";
}
pub trait IConfirmationArgs_Impl: ICommandResultArgs_Impl {
    fn Title(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn Description(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn PrimaryCommand(&self) -> windows_core::Result<ICommand>;
    fn IsPrimaryCommandCritical(&self) -> windows_core::Result<bool>;
}
impl IConfirmationArgs_Vtbl {
    pub const fn new<Identity: IConfirmationArgs_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Title<Identity: IConfirmationArgs_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IConfirmationArgs_Impl::Title(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Description<
            Identity: IConfirmationArgs_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IConfirmationArgs_Impl::Description(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn PrimaryCommand<
            Identity: IConfirmationArgs_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IConfirmationArgs_Impl::PrimaryCommand(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn IsPrimaryCommandCritical<
            Identity: IConfirmationArgs_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut bool,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IConfirmationArgs_Impl::IsPrimaryCommandCritical(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Title: Title::<Identity, OFFSET>,
            Description: Description::<Identity, OFFSET>,
            PrimaryCommand: PrimaryCommand::<Identity, OFFSET>,
            IsPrimaryCommandCritical: IsPrimaryCommandCritical::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IConfirmationArgs as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IConfirmationArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Title: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Description: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PrimaryCommand: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IsPrimaryCommandCritical:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContent,
    IContent_Vtbl,
    0xb64def0f_8911_4afa_8f8f_042bd778d088,
    b"Microsoft.CommandPalette.Extensions.IContent"
);
windows_core::imp::interface_hierarchy!(
    IContent,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IContent, INotifyPropChanged);
impl IContent {
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for IContent {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IContent";
}
pub trait IContent_Impl: INotifyPropChanged_Impl {}
impl IContent_Vtbl {
    pub const fn new<Identity: IContent_Impl, const OFFSET: isize>() -> Self {
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IContent as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IContent_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IContentPage,
    IContentPage_Vtbl,
    0xd010f4f9_45f4_5f33_8477_e00e56a780d6,
    b"Microsoft.CommandPalette.Extensions.IContentPage"
);
windows_core::imp::interface_hierarchy!(
    IContentPage,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    IContentPage,
    ICommand,
    INotifyItemsChanged,
    INotifyPropChanged,
    IPage
);
impl IContentPage {
    pub fn GetContent(&self) -> windows_core::Result<windows_core::Array<IContent>> {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).GetContent)(
                windows_core::Interface::as_raw(self),
                &mut result_size__,
                &mut result__,
            )
            .map(|| windows_core::Array::<IContent>::from_raw_parts(result__.cast(), result_size__))
        }
    }
    pub fn Details(&self) -> windows_core::Result<IDetails> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Details)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Commands(&self) -> windows_core::Result<windows_core::Array<IContextItem>> {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).Commands)(
                windows_core::Interface::as_raw(self),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<IContextItem>::from_raw_parts(result__.cast(), result_size__)
            })
        }
    }
    pub fn Name(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommand>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Name)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Id(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommand>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Id)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Icon(&self) -> windows_core::Result<IIconInfo> {
        let this = &windows_core::Interface::cast::<ICommand>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Icon)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ItemsChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IItemsChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyItemsChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IItemsChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).ItemsChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveItemsChanged,
            ))
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
    pub fn Title(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<IPage>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Title)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn IsLoading(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IPage>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsLoading)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn AccentColor(&self) -> windows_core::Result<OptionalColor> {
        let this = &windows_core::Interface::cast::<IPage>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AccentColor)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeName for IContentPage {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IContentPage";
}
pub trait IContentPage_Impl:
    ICommand_Impl + INotifyItemsChanged_Impl + INotifyPropChanged_Impl + IPage_Impl
{
    fn GetContent(&self) -> windows_core::Result<windows_core::Array<IContent>>;
    fn Details(&self) -> windows_core::Result<IDetails>;
    fn Commands(&self) -> windows_core::Result<windows_core::Array<IContextItem>>;
}
impl IContentPage_Vtbl {
    pub const fn new<Identity: IContentPage_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn GetContent<Identity: IContentPage_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result_size__: *mut u32,
            result__: *mut *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IContentPage_Impl::GetContent(this) {
                    Ok(ok__) => {
                        let (ok_data__, ok_data_len__) = ok__.into_abi();
                        result__.write(ok_data__.cast());
                        result_size__.write(ok_data_len__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        result_size__.write(0);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Details<Identity: IContentPage_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IContentPage_Impl::Details(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Commands<Identity: IContentPage_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result_size__: *mut u32,
            result__: *mut *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IContentPage_Impl::Commands(this) {
                    Ok(ok__) => {
                        let (ok_data__, ok_data_len__) = ok__.into_abi();
                        result__.write(ok_data__.cast());
                        result_size__.write(ok_data_len__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        result_size__.write(0);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            GetContent: GetContent::<Identity, OFFSET>,
            Details: Details::<Identity, OFFSET>,
            Commands: Commands::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IContentPage as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IContentPage_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetContent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Details: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Commands: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IContextItem,
    IContextItem_Vtbl,
    0xc78b9851_e76b_43ee_8f76_da5ba14e69a4,
    b"Microsoft.CommandPalette.Extensions.IContextItem"
);
windows_core::imp::interface_hierarchy!(
    IContextItem,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeName for IContextItem {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IContextItem";
}
pub trait IContextItem_Impl: windows_core::IUnknownImpl {}
impl IContextItem_Vtbl {
    pub const fn new<Identity: IContextItem_Impl, const OFFSET: isize>() -> Self {
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IContextItem as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IContextItem_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IDetails,
    IDetails_Vtbl,
    0xb3cddfa4_3dce_58de_aa6b_f03f01a8702f,
    b"Microsoft.CommandPalette.Extensions.IDetails"
);
windows_core::imp::interface_hierarchy!(
    IDetails,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IDetails {
    pub fn HeroImage(&self) -> windows_core::Result<IIconInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).HeroImage)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Title(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Title)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Body(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Body)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Metadata(&self) -> windows_core::Result<windows_core::Array<IDetailsElement>> {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).Metadata)(
                windows_core::Interface::as_raw(self),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<IDetailsElement>::from_raw_parts(
                    result__.cast(),
                    result_size__,
                )
            })
        }
    }
}
impl windows_core::RuntimeName for IDetails {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IDetails";
}
pub trait IDetails_Impl: windows_core::IUnknownImpl {
    fn HeroImage(&self) -> windows_core::Result<IIconInfo>;
    fn Title(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn Body(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn Metadata(&self) -> windows_core::Result<windows_core::Array<IDetailsElement>>;
}
impl IDetails_Vtbl {
    pub const fn new<Identity: IDetails_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn HeroImage<Identity: IDetails_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IDetails_Impl::HeroImage(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Title<Identity: IDetails_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IDetails_Impl::Title(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Body<Identity: IDetails_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IDetails_Impl::Body(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Metadata<Identity: IDetails_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result_size__: *mut u32,
            result__: *mut *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IDetails_Impl::Metadata(this) {
                    Ok(ok__) => {
                        let (ok_data__, ok_data_len__) = ok__.into_abi();
                        result__.write(ok_data__.cast());
                        result_size__.write(ok_data_len__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        result_size__.write(0);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            HeroImage: HeroImage::<Identity, OFFSET>,
            Title: Title::<Identity, OFFSET>,
            Body: Body::<Identity, OFFSET>,
            Metadata: Metadata::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IDetails as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IDetails_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub HeroImage: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Title: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Body: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Metadata: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDetailsCommands,
    IDetailsCommands_Vtbl,
    0xb1f3ddcc_a47c_5480_9495_4f7ec06fc781,
    b"Microsoft.CommandPalette.Extensions.IDetailsCommands"
);
windows_core::imp::interface_hierarchy!(
    IDetailsCommands,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IDetailsCommands, IDetailsData);
impl IDetailsCommands {
    pub fn Commands(&self) -> windows_core::Result<windows_core::Array<ICommand>> {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).Commands)(
                windows_core::Interface::as_raw(self),
                &mut result_size__,
                &mut result__,
            )
            .map(|| windows_core::Array::<ICommand>::from_raw_parts(result__.cast(), result_size__))
        }
    }
}
impl windows_core::RuntimeName for IDetailsCommands {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IDetailsCommands";
}
pub trait IDetailsCommands_Impl: IDetailsData_Impl {
    fn Commands(&self) -> windows_core::Result<windows_core::Array<ICommand>>;
}
impl IDetailsCommands_Vtbl {
    pub const fn new<Identity: IDetailsCommands_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Commands<Identity: IDetailsCommands_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result_size__: *mut u32,
            result__: *mut *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IDetailsCommands_Impl::Commands(this) {
                    Ok(ok__) => {
                        let (ok_data__, ok_data_len__) = ok__.into_abi();
                        result__.write(ok_data__.cast());
                        result_size__.write(ok_data_len__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        result_size__.write(0);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Commands: Commands::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IDetailsCommands as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IDetailsCommands_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Commands: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDetailsData,
    IDetailsData_Vtbl,
    0x6a6dd345_37a3_4a1e_914d_4f658a4d583d,
    b"Microsoft.CommandPalette.Extensions.IDetailsData"
);
windows_core::imp::interface_hierarchy!(
    IDetailsData,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeName for IDetailsData {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IDetailsData";
}
pub trait IDetailsData_Impl: windows_core::IUnknownImpl {}
impl IDetailsData_Vtbl {
    pub const fn new<Identity: IDetailsData_Impl, const OFFSET: isize>() -> Self {
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IDetailsData as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IDetailsData_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IDetailsElement,
    IDetailsElement_Vtbl,
    0x88c2560d_0986_5450_97ca_eab16bfb1da5,
    b"Microsoft.CommandPalette.Extensions.IDetailsElement"
);
windows_core::imp::interface_hierarchy!(
    IDetailsElement,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IDetailsElement {
    pub fn Key(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Key)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Data(&self) -> windows_core::Result<IDetailsData> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Data)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeName for IDetailsElement {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IDetailsElement";
}
pub trait IDetailsElement_Impl: windows_core::IUnknownImpl {
    fn Key(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn Data(&self) -> windows_core::Result<IDetailsData>;
}
impl IDetailsElement_Vtbl {
    pub const fn new<Identity: IDetailsElement_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Key<Identity: IDetailsElement_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IDetailsElement_Impl::Key(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Data<Identity: IDetailsElement_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IDetailsElement_Impl::Data(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Key: Key::<Identity, OFFSET>,
            Data: Data::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IDetailsElement as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IDetailsElement_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Key: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Data: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDetailsLink,
    IDetailsLink_Vtbl,
    0xc4b963e6_dbbc_5129_b9c2_b922362f86ea,
    b"Microsoft.CommandPalette.Extensions.IDetailsLink"
);
windows_core::imp::interface_hierarchy!(
    IDetailsLink,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IDetailsLink, IDetailsData);
impl IDetailsLink {
    pub fn Link(&self) -> windows_core::Result<Uri> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Link)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Text(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Text)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
}
impl windows_core::RuntimeName for IDetailsLink {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IDetailsLink";
}
pub trait IDetailsLink_Impl: IDetailsData_Impl {
    fn Link(&self) -> windows_core::Result<Uri>;
    fn Text(&self) -> windows_core::Result<windows_core::HSTRING>;
}
impl IDetailsLink_Vtbl {
    pub const fn new<Identity: IDetailsLink_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Link<Identity: IDetailsLink_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IDetailsLink_Impl::Link(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Text<Identity: IDetailsLink_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IDetailsLink_Impl::Text(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Link: Link::<Identity, OFFSET>,
            Text: Text::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IDetailsLink as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IDetailsLink_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Link: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Text: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDetailsSeparator,
    IDetailsSeparator_Vtbl,
    0x58070392_02bb_4e89_9beb_47ceb8c3d741,
    b"Microsoft.CommandPalette.Extensions.IDetailsSeparator"
);
windows_core::imp::interface_hierarchy!(
    IDetailsSeparator,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IDetailsSeparator, IDetailsData);
impl windows_core::RuntimeName for IDetailsSeparator {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IDetailsSeparator";
}
pub trait IDetailsSeparator_Impl: IDetailsData_Impl {}
impl IDetailsSeparator_Vtbl {
    pub const fn new<Identity: IDetailsSeparator_Impl, const OFFSET: isize>() -> Self {
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IDetailsSeparator as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IDetailsSeparator_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IDetailsTags,
    IDetailsTags_Vtbl,
    0x65e9de79_3397_5025_873e_71bbbbc2a593,
    b"Microsoft.CommandPalette.Extensions.IDetailsTags"
);
windows_core::imp::interface_hierarchy!(
    IDetailsTags,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IDetailsTags, IDetailsData);
impl IDetailsTags {
    pub fn Tags(&self) -> windows_core::Result<windows_core::Array<ITag>> {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).Tags)(
                windows_core::Interface::as_raw(self),
                &mut result_size__,
                &mut result__,
            )
            .map(|| windows_core::Array::<ITag>::from_raw_parts(result__.cast(), result_size__))
        }
    }
}
impl windows_core::RuntimeName for IDetailsTags {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IDetailsTags";
}
pub trait IDetailsTags_Impl: IDetailsData_Impl {
    fn Tags(&self) -> windows_core::Result<windows_core::Array<ITag>>;
}
impl IDetailsTags_Vtbl {
    pub const fn new<Identity: IDetailsTags_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Tags<Identity: IDetailsTags_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result_size__: *mut u32,
            result__: *mut *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IDetailsTags_Impl::Tags(this) {
                    Ok(ok__) => {
                        let (ok_data__, ok_data_len__) = ok__.into_abi();
                        result__.write(ok_data__.cast());
                        result_size__.write(ok_data_len__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        result_size__.write(0);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Tags: Tags::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IDetailsTags as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IDetailsTags_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Tags: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IDynamicListPage,
    IDynamicListPage_Vtbl,
    0x147bbfd4_6b4c_51db_af17_88b585a0e6e2,
    b"Microsoft.CommandPalette.Extensions.IDynamicListPage"
);
windows_core::imp::interface_hierarchy!(
    IDynamicListPage,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    IDynamicListPage,
    ICommand,
    IListPage,
    INotifyItemsChanged,
    INotifyPropChanged,
    IPage
);
impl IDynamicListPage {
    pub fn SetSearchText(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetSearchText)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn Name(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommand>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Name)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Id(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommand>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Id)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Icon(&self) -> windows_core::Result<IIconInfo> {
        let this = &windows_core::Interface::cast::<ICommand>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Icon)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn SearchText(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<IListPage>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).SearchText)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn PlaceholderText(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<IListPage>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).PlaceholderText)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn ShowDetails(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IListPage>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).ShowDetails)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Filters(&self) -> windows_core::Result<IFilters> {
        let this = &windows_core::Interface::cast::<IListPage>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Filters)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GridProperties(&self) -> windows_core::Result<IGridProperties> {
        let this = &windows_core::Interface::cast::<IListPage>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).GridProperties)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn HasMoreItems(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IListPage>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).HasMoreItems)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn EmptyContent(&self) -> windows_core::Result<ICommandItem> {
        let this = &windows_core::Interface::cast::<IListPage>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).EmptyContent)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetItems(&self) -> windows_core::Result<windows_core::Array<IListItem>> {
        let this = &windows_core::Interface::cast::<IListPage>(self)?;
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(this).GetItems)(
                windows_core::Interface::as_raw(this),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<IListItem>::from_raw_parts(result__.cast(), result_size__)
            })
        }
    }
    pub fn LoadMore(&self) -> windows_core::Result<()> {
        let this = &windows_core::Interface::cast::<IListPage>(self)?;
        unsafe {
            (windows_core::Interface::vtable(this).LoadMore)(windows_core::Interface::as_raw(this))
                .ok()
        }
    }
    pub fn ItemsChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IItemsChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyItemsChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IItemsChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).ItemsChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveItemsChanged,
            ))
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
    pub fn Title(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<IPage>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Title)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn IsLoading(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IPage>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsLoading)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn AccentColor(&self) -> windows_core::Result<OptionalColor> {
        let this = &windows_core::Interface::cast::<IPage>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AccentColor)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeName for IDynamicListPage {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IDynamicListPage";
}
pub trait IDynamicListPage_Impl:
    ICommand_Impl + IListPage_Impl + INotifyItemsChanged_Impl + INotifyPropChanged_Impl + IPage_Impl
{
    fn SetSearchText(&self, value: &windows_core::HSTRING) -> windows_core::Result<()>;
}
impl IDynamicListPage_Vtbl {
    pub const fn new<Identity: IDynamicListPage_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn SetSearchText<
            Identity: IDynamicListPage_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            value: *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IDynamicListPage_Impl::SetSearchText(this, &*(&raw const value).cast()).into()
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            SetSearchText: SetSearchText::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IDynamicListPage as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IDynamicListPage_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SetSearchText: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IExtendedAttributesProvider,
    IExtendedAttributesProvider_Vtbl,
    0xf9677ab1_9cc8_5a19_9c49_5ddea4bfd04f,
    b"Microsoft.CommandPalette.Extensions.IExtendedAttributesProvider"
);
windows_core::imp::interface_hierarchy!(
    IExtendedAttributesProvider,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IExtendedAttributesProvider {
    pub fn GetProperties(
        &self,
    ) -> windows_core::Result<
        windows_collections::IMap<windows_core::HSTRING, windows_core::IInspectable>,
    > {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetProperties)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeName for IExtendedAttributesProvider {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IExtendedAttributesProvider";
}
pub trait IExtendedAttributesProvider_Impl: windows_core::IUnknownImpl {
    fn GetProperties(
        &self,
    ) -> windows_core::Result<
        windows_collections::IMap<windows_core::HSTRING, windows_core::IInspectable>,
    >;
}
impl IExtendedAttributesProvider_Vtbl {
    pub const fn new<Identity: IExtendedAttributesProvider_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn GetProperties<
            Identity: IExtendedAttributesProvider_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IExtendedAttributesProvider_Impl::GetProperties(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            GetProperties: GetProperties::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IExtendedAttributesProvider as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IExtendedAttributesProvider_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetProperties: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IExtension,
    IExtension_Vtbl,
    0xd5f951d9_661b_51e0_9cb8_d83bef0098e4,
    b"Microsoft.CommandPalette.Extensions.IExtension"
);
windows_core::imp::interface_hierarchy!(
    IExtension,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IExtension {
    pub fn GetProvider(
        &self,
        providertype: ProviderType,
    ) -> windows_core::Result<windows_core::IInspectable> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GetProvider)(
                windows_core::Interface::as_raw(self),
                providertype,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Dispose(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).Dispose)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
}
impl windows_core::RuntimeName for IExtension {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IExtension";
}
pub trait IExtension_Impl: windows_core::IUnknownImpl {
    fn GetProvider(
        &self,
        providerType: ProviderType,
    ) -> windows_core::Result<windows_core::IInspectable>;
    fn Dispose(&self) -> windows_core::Result<()>;
}
impl IExtension_Vtbl {
    pub const fn new<Identity: IExtension_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn GetProvider<Identity: IExtension_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            providertype: ProviderType,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IExtension_Impl::GetProvider(this, providertype) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Dispose<Identity: IExtension_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IExtension_Impl::Dispose(this).into()
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            GetProvider: GetProvider::<Identity, OFFSET>,
            Dispose: Dispose::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IExtension as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IExtension_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub GetProvider: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        ProviderType,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Dispose: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IExtensionHost,
    IExtensionHost_Vtbl,
    0xf5c20246_317f_55f7_b3e2_d06815d752d7,
    b"Microsoft.CommandPalette.Extensions.IExtensionHost"
);
windows_core::imp::interface_hierarchy!(
    IExtensionHost,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IExtensionHost {
    pub fn ShowStatus<P0>(
        &self,
        message: P0,
        context: StatusContext,
    ) -> windows_core::Result<windows_future::IAsyncAction>
    where
        P0: windows_core::Param<IStatusMessage>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ShowStatus)(
                windows_core::Interface::as_raw(self),
                message.param().abi(),
                context,
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn HideStatus<P0>(&self, message: P0) -> windows_core::Result<windows_future::IAsyncAction>
    where
        P0: windows_core::Param<IStatusMessage>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).HideStatus)(
                windows_core::Interface::as_raw(self),
                message.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn LogMessage<P0>(&self, message: P0) -> windows_core::Result<windows_future::IAsyncAction>
    where
        P0: windows_core::Param<ILogMessage>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).LogMessage)(
                windows_core::Interface::as_raw(self),
                message.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeName for IExtensionHost {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IExtensionHost";
}
pub trait IExtensionHost_Impl: windows_core::IUnknownImpl {
    fn ShowStatus(
        &self,
        message: windows_core::Ref<IStatusMessage>,
        context: StatusContext,
    ) -> windows_core::Result<windows_future::IAsyncAction>;
    fn HideStatus(
        &self,
        message: windows_core::Ref<IStatusMessage>,
    ) -> windows_core::Result<windows_future::IAsyncAction>;
    fn LogMessage(
        &self,
        message: windows_core::Ref<ILogMessage>,
    ) -> windows_core::Result<windows_future::IAsyncAction>;
}
impl IExtensionHost_Vtbl {
    pub const fn new<Identity: IExtensionHost_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn ShowStatus<Identity: IExtensionHost_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            message: *mut core::ffi::c_void,
            context: StatusContext,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IExtensionHost_Impl::ShowStatus(
                    this,
                    core::mem::transmute_copy(&message),
                    context,
                ) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn HideStatus<Identity: IExtensionHost_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            message: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IExtensionHost_Impl::HideStatus(this, core::mem::transmute_copy(&message)) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn LogMessage<Identity: IExtensionHost_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            message: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IExtensionHost_Impl::LogMessage(this, core::mem::transmute_copy(&message)) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            ShowStatus: ShowStatus::<Identity, OFFSET>,
            HideStatus: HideStatus::<Identity, OFFSET>,
            LogMessage: LogMessage::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IExtensionHost as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IExtensionHost_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ShowStatus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        StatusContext,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub HideStatus: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub LogMessage: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IFallbackCommandItem,
    IFallbackCommandItem_Vtbl,
    0xd86771e2_c6ee_59ec_8fdc_9abe5dce2d1e,
    b"Microsoft.CommandPalette.Extensions.IFallbackCommandItem"
);
windows_core::imp::interface_hierarchy!(
    IFallbackCommandItem,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IFallbackCommandItem, ICommandItem, INotifyPropChanged);
impl IFallbackCommandItem {
    pub fn FallbackHandler(&self) -> windows_core::Result<IFallbackHandler> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).FallbackHandler)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn DisplayTitle(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DisplayTitle)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Command(&self) -> windows_core::Result<ICommand> {
        let this = &windows_core::Interface::cast::<ICommandItem>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Command)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn MoreCommands(&self) -> windows_core::Result<windows_core::Array<IContextItem>> {
        let this = &windows_core::Interface::cast::<ICommandItem>(self)?;
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(this).MoreCommands)(
                windows_core::Interface::as_raw(this),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<IContextItem>::from_raw_parts(result__.cast(), result_size__)
            })
        }
    }
    pub fn Icon(&self) -> windows_core::Result<IIconInfo> {
        let this = &windows_core::Interface::cast::<ICommandItem>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Icon)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Title(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommandItem>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Title)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Subtitle(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommandItem>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Subtitle)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for IFallbackCommandItem {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IFallbackCommandItem";
}
pub trait IFallbackCommandItem_Impl: ICommandItem_Impl + INotifyPropChanged_Impl {
    fn FallbackHandler(&self) -> windows_core::Result<IFallbackHandler>;
    fn DisplayTitle(&self) -> windows_core::Result<windows_core::HSTRING>;
}
impl IFallbackCommandItem_Vtbl {
    pub const fn new<Identity: IFallbackCommandItem_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn FallbackHandler<
            Identity: IFallbackCommandItem_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IFallbackCommandItem_Impl::FallbackHandler(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn DisplayTitle<
            Identity: IFallbackCommandItem_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IFallbackCommandItem_Impl::DisplayTitle(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            FallbackHandler: FallbackHandler::<Identity, OFFSET>,
            DisplayTitle: DisplayTitle::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IFallbackCommandItem as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IFallbackCommandItem_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub FallbackHandler: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DisplayTitle: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IFallbackCommandItem2,
    IFallbackCommandItem2_Vtbl,
    0x69ce3c21_d5a2_5839_9a4b_d989a206488d,
    b"Microsoft.CommandPalette.Extensions.IFallbackCommandItem2"
);
windows_core::imp::interface_hierarchy!(
    IFallbackCommandItem2,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    IFallbackCommandItem2,
    ICommandItem,
    IFallbackCommandItem,
    INotifyPropChanged
);
impl IFallbackCommandItem2 {
    pub fn Id(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Id)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Command(&self) -> windows_core::Result<ICommand> {
        let this = &windows_core::Interface::cast::<ICommandItem>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Command)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn MoreCommands(&self) -> windows_core::Result<windows_core::Array<IContextItem>> {
        let this = &windows_core::Interface::cast::<ICommandItem>(self)?;
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(this).MoreCommands)(
                windows_core::Interface::as_raw(this),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<IContextItem>::from_raw_parts(result__.cast(), result_size__)
            })
        }
    }
    pub fn Icon(&self) -> windows_core::Result<IIconInfo> {
        let this = &windows_core::Interface::cast::<ICommandItem>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Icon)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Title(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommandItem>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Title)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Subtitle(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommandItem>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Subtitle)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn FallbackHandler(&self) -> windows_core::Result<IFallbackHandler> {
        let this = &windows_core::Interface::cast::<IFallbackCommandItem>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).FallbackHandler)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn DisplayTitle(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<IFallbackCommandItem>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).DisplayTitle)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for IFallbackCommandItem2 {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IFallbackCommandItem2";
}
pub trait IFallbackCommandItem2_Impl:
    ICommandItem_Impl + IFallbackCommandItem_Impl + INotifyPropChanged_Impl
{
    fn Id(&self) -> windows_core::Result<windows_core::HSTRING>;
}
impl IFallbackCommandItem2_Vtbl {
    pub const fn new<Identity: IFallbackCommandItem2_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Id<Identity: IFallbackCommandItem2_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IFallbackCommandItem2_Impl::Id(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Id: Id::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IFallbackCommandItem2 as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IFallbackCommandItem2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Id: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IFallbackHandler,
    IFallbackHandler_Vtbl,
    0xa8b5a17b_0590_57a8_ae81_05df2224139a,
    b"Microsoft.CommandPalette.Extensions.IFallbackHandler"
);
windows_core::imp::interface_hierarchy!(
    IFallbackHandler,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IFallbackHandler {
    pub fn UpdateQuery(&self, query: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).UpdateQuery)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(query),
            )
            .ok()
        }
    }
}
impl windows_core::RuntimeName for IFallbackHandler {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IFallbackHandler";
}
pub trait IFallbackHandler_Impl: windows_core::IUnknownImpl {
    fn UpdateQuery(&self, query: &windows_core::HSTRING) -> windows_core::Result<()>;
}
impl IFallbackHandler_Vtbl {
    pub const fn new<Identity: IFallbackHandler_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn UpdateQuery<
            Identity: IFallbackHandler_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            query: *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IFallbackHandler_Impl::UpdateQuery(this, &*(&raw const query).cast()).into()
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            UpdateQuery: UpdateQuery::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IFallbackHandler as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IFallbackHandler_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub UpdateQuery: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IFilter,
    IFilter_Vtbl,
    0x5c61322c_0344_53f5_a178_7701be429195,
    b"Microsoft.CommandPalette.Extensions.IFilter"
);
windows_core::imp::interface_hierarchy!(
    IFilter,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IFilter, IFilterItem, INotifyPropChanged);
impl IFilter {
    pub fn Id(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Id)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Name(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Name)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Icon(&self) -> windows_core::Result<IIconInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Icon)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for IFilter {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IFilter";
}
pub trait IFilter_Impl: IFilterItem_Impl + INotifyPropChanged_Impl {
    fn Id(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn Name(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn Icon(&self) -> windows_core::Result<IIconInfo>;
}
impl IFilter_Vtbl {
    pub const fn new<Identity: IFilter_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Id<Identity: IFilter_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IFilter_Impl::Id(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Name<Identity: IFilter_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IFilter_Impl::Name(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Icon<Identity: IFilter_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IFilter_Impl::Icon(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Id: Id::<Identity, OFFSET>,
            Name: Name::<Identity, OFFSET>,
            Icon: Icon::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IFilter as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IFilter_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Id: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Name: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Icon: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IFilterItem,
    IFilterItem_Vtbl,
    0xef5db50c_d26b_4aee_9343_9f98739ab411,
    b"Microsoft.CommandPalette.Extensions.IFilterItem"
);
windows_core::imp::interface_hierarchy!(
    IFilterItem,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl windows_core::RuntimeName for IFilterItem {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IFilterItem";
}
pub trait IFilterItem_Impl: windows_core::IUnknownImpl {}
impl IFilterItem_Vtbl {
    pub const fn new<Identity: IFilterItem_Impl, const OFFSET: isize>() -> Self {
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IFilterItem as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IFilterItem_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IFilters,
    IFilters_Vtbl,
    0x3fd88fb7_9930_570f_bb43_6216bd571166,
    b"Microsoft.CommandPalette.Extensions.IFilters"
);
windows_core::imp::interface_hierarchy!(
    IFilters,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IFilters {
    pub fn CurrentFilterId(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).CurrentFilterId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetCurrentFilterId(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetCurrentFilterId)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn GetFilters(&self) -> windows_core::Result<windows_core::Array<IFilterItem>> {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).GetFilters)(
                windows_core::Interface::as_raw(self),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<IFilterItem>::from_raw_parts(result__.cast(), result_size__)
            })
        }
    }
}
impl windows_core::RuntimeName for IFilters {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IFilters";
}
pub trait IFilters_Impl: windows_core::IUnknownImpl {
    fn CurrentFilterId(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn SetCurrentFilterId(&self, value: &windows_core::HSTRING) -> windows_core::Result<()>;
    fn GetFilters(&self) -> windows_core::Result<windows_core::Array<IFilterItem>>;
}
impl IFilters_Vtbl {
    pub const fn new<Identity: IFilters_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn CurrentFilterId<Identity: IFilters_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IFilters_Impl::CurrentFilterId(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn SetCurrentFilterId<
            Identity: IFilters_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            value: *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IFilters_Impl::SetCurrentFilterId(this, &*(&raw const value).cast()).into()
            }
        }
        unsafe extern "system" fn GetFilters<Identity: IFilters_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result_size__: *mut u32,
            result__: *mut *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IFilters_Impl::GetFilters(this) {
                    Ok(ok__) => {
                        let (ok_data__, ok_data_len__) = ok__.into_abi();
                        result__.write(ok_data__.cast());
                        result_size__.write(ok_data_len__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        result_size__.write(0);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            CurrentFilterId: CurrentFilterId::<Identity, OFFSET>,
            SetCurrentFilterId: SetCurrentFilterId::<Identity, OFFSET>,
            GetFilters: GetFilters::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IFilters as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IFilters_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub CurrentFilterId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetCurrentFilterId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetFilters: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IFormContent,
    IFormContent_Vtbl,
    0x8303ba47_2fdf_50ab_b8b5_5bbf75a7b32d,
    b"Microsoft.CommandPalette.Extensions.IFormContent"
);
windows_core::imp::interface_hierarchy!(
    IFormContent,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IFormContent, IContent, INotifyPropChanged);
impl IFormContent {
    pub fn TemplateJson(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TemplateJson)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn DataJson(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).DataJson)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn StateJson(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).StateJson)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SubmitForm(
        &self,
        inputs: &windows_core::HSTRING,
        data: &windows_core::HSTRING,
    ) -> windows_core::Result<ICommandResult> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SubmitForm)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(inputs),
                core::mem::transmute_copy(data),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for IFormContent {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IFormContent";
}
pub trait IFormContent_Impl: IContent_Impl + INotifyPropChanged_Impl {
    fn TemplateJson(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn DataJson(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn StateJson(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn SubmitForm(
        &self,
        inputs: &windows_core::HSTRING,
        data: &windows_core::HSTRING,
    ) -> windows_core::Result<ICommandResult>;
}
impl IFormContent_Vtbl {
    pub const fn new<Identity: IFormContent_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn TemplateJson<Identity: IFormContent_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IFormContent_Impl::TemplateJson(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn DataJson<Identity: IFormContent_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IFormContent_Impl::DataJson(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn StateJson<Identity: IFormContent_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IFormContent_Impl::StateJson(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn SubmitForm<Identity: IFormContent_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            inputs: *mut core::ffi::c_void,
            data: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IFormContent_Impl::SubmitForm(
                    this,
                    &*(&raw const inputs).cast(),
                    &*(&raw const data).cast(),
                ) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            TemplateJson: TemplateJson::<Identity, OFFSET>,
            DataJson: DataJson::<Identity, OFFSET>,
            StateJson: StateJson::<Identity, OFFSET>,
            SubmitForm: SubmitForm::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IFormContent as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IFormContent_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub TemplateJson: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub DataJson: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub StateJson: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SubmitForm: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IGalleryGridLayout,
    IGalleryGridLayout_Vtbl,
    0xe2cd9402_042b_5bd3_92d5_e81b48f39024,
    b"Microsoft.CommandPalette.Extensions.IGalleryGridLayout"
);
windows_core::imp::interface_hierarchy!(
    IGalleryGridLayout,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IGalleryGridLayout, IGridProperties, INotifyPropChanged);
impl IGalleryGridLayout {
    pub fn ShowTitle(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ShowTitle)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ShowSubtitle(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ShowSubtitle)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for IGalleryGridLayout {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IGalleryGridLayout";
}
pub trait IGalleryGridLayout_Impl: IGridProperties_Impl + INotifyPropChanged_Impl {
    fn ShowTitle(&self) -> windows_core::Result<bool>;
    fn ShowSubtitle(&self) -> windows_core::Result<bool>;
}
impl IGalleryGridLayout_Vtbl {
    pub const fn new<Identity: IGalleryGridLayout_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn ShowTitle<
            Identity: IGalleryGridLayout_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut bool,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IGalleryGridLayout_Impl::ShowTitle(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn ShowSubtitle<
            Identity: IGalleryGridLayout_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut bool,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IGalleryGridLayout_Impl::ShowSubtitle(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            ShowTitle: ShowTitle::<Identity, OFFSET>,
            ShowSubtitle: ShowSubtitle::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IGalleryGridLayout as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IGalleryGridLayout_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ShowTitle:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub ShowSubtitle:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IGoToPageArgs,
    IGoToPageArgs_Vtbl,
    0xabddda87_5db9_5aff_82a7_ac8bb0ae00d5,
    b"Microsoft.CommandPalette.Extensions.IGoToPageArgs"
);
windows_core::imp::interface_hierarchy!(
    IGoToPageArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IGoToPageArgs, ICommandResultArgs);
impl IGoToPageArgs {
    pub fn PageId(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PageId)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn NavigationMode(&self) -> windows_core::Result<NavigationMode> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).NavigationMode)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeName for IGoToPageArgs {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IGoToPageArgs";
}
pub trait IGoToPageArgs_Impl: ICommandResultArgs_Impl {
    fn PageId(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn NavigationMode(&self) -> windows_core::Result<NavigationMode>;
}
impl IGoToPageArgs_Vtbl {
    pub const fn new<Identity: IGoToPageArgs_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn PageId<Identity: IGoToPageArgs_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IGoToPageArgs_Impl::PageId(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn NavigationMode<
            Identity: IGoToPageArgs_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut NavigationMode,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IGoToPageArgs_Impl::NavigationMode(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            PageId: PageId::<Identity, OFFSET>,
            NavigationMode: NavigationMode::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IGoToPageArgs as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IGoToPageArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PageId: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub NavigationMode: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut NavigationMode,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IGridProperties,
    IGridProperties_Vtbl,
    0x50c6f080_1cbe_4ce4_b92f_da2f116ed524,
    b"Microsoft.CommandPalette.Extensions.IGridProperties"
);
windows_core::imp::interface_hierarchy!(
    IGridProperties,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IGridProperties, INotifyPropChanged);
impl IGridProperties {
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for IGridProperties {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IGridProperties";
}
pub trait IGridProperties_Impl: INotifyPropChanged_Impl {}
impl IGridProperties_Vtbl {
    pub const fn new<Identity: IGridProperties_Impl, const OFFSET: isize>() -> Self {
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IGridProperties as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IGridProperties_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
pub type IID = windows_core::GUID;
windows_core::imp::define_winrt_interface!(
    IIconData,
    IIconData_Vtbl,
    0xc1471dd4_de50_5aca_bca0_d295afd1e0f4,
    b"Microsoft.CommandPalette.Extensions.IIconData"
);
windows_core::imp::interface_hierarchy!(
    IIconData,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IIconData {
    pub fn Icon(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Icon)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Data(&self) -> windows_core::Result<IRandomAccessStreamReference> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Data)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeName for IIconData {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IIconData";
}
pub trait IIconData_Impl: windows_core::IUnknownImpl {
    fn Icon(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn Data(&self) -> windows_core::Result<IRandomAccessStreamReference>;
}
impl IIconData_Vtbl {
    pub const fn new<Identity: IIconData_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Icon<Identity: IIconData_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IIconData_Impl::Icon(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Data<Identity: IIconData_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IIconData_Impl::Data(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Icon: Icon::<Identity, OFFSET>,
            Data: Data::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IIconData as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IIconData_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Icon: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Data: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IIconInfo,
    IIconInfo_Vtbl,
    0xcc825dbb_c9b0_551d_9506_ba67bf4f96f0,
    b"Microsoft.CommandPalette.Extensions.IIconInfo"
);
windows_core::imp::interface_hierarchy!(
    IIconInfo,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IIconInfo {
    pub fn Light(&self) -> windows_core::Result<IIconData> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Light)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Dark(&self) -> windows_core::Result<IIconData> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Dark)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeName for IIconInfo {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IIconInfo";
}
pub trait IIconInfo_Impl: windows_core::IUnknownImpl {
    fn Light(&self) -> windows_core::Result<IIconData>;
    fn Dark(&self) -> windows_core::Result<IIconData>;
}
impl IIconInfo_Vtbl {
    pub const fn new<Identity: IIconInfo_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Light<Identity: IIconInfo_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IIconInfo_Impl::Light(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Dark<Identity: IIconInfo_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IIconInfo_Impl::Dark(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Light: Light::<Identity, OFFSET>,
            Dark: Dark::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IIconInfo as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IIconInfo_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Light: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Dark: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IImageContent,
    IImageContent_Vtbl,
    0x0b454caf_2b44_590c_9922_4d0f6efc501d,
    b"Microsoft.CommandPalette.Extensions.IImageContent"
);
windows_core::imp::interface_hierarchy!(
    IImageContent,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IImageContent, IContent, INotifyPropChanged);
impl IImageContent {
    pub fn Image(&self) -> windows_core::Result<IIconInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Image)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn MaxWidth(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MaxWidth)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn MaxHeight(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).MaxHeight)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for IImageContent {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IImageContent";
}
pub trait IImageContent_Impl: IContent_Impl + INotifyPropChanged_Impl {
    fn Image(&self) -> windows_core::Result<IIconInfo>;
    fn MaxWidth(&self) -> windows_core::Result<i32>;
    fn MaxHeight(&self) -> windows_core::Result<i32>;
}
impl IImageContent_Vtbl {
    pub const fn new<Identity: IImageContent_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Image<Identity: IImageContent_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IImageContent_Impl::Image(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn MaxWidth<Identity: IImageContent_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut i32,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IImageContent_Impl::MaxWidth(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn MaxHeight<Identity: IImageContent_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut i32,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IImageContent_Impl::MaxHeight(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Image: Image::<Identity, OFFSET>,
            MaxWidth: MaxWidth::<Identity, OFFSET>,
            MaxHeight: MaxHeight::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IImageContent as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IImageContent_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Image: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub MaxWidth:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
    pub MaxHeight:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IInvokableCommand,
    IInvokableCommand_Vtbl,
    0xead3d30b_3ec3_50ab_b1ec_b026cc7fd240,
    b"Microsoft.CommandPalette.Extensions.IInvokableCommand"
);
windows_core::imp::interface_hierarchy!(
    IInvokableCommand,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IInvokableCommand, ICommand, INotifyPropChanged);
impl IInvokableCommand {
    pub fn Invoke<P0>(&self, sender: P0) -> windows_core::Result<ICommandResult>
    where
        P0: windows_core::Param<windows_core::IInspectable>,
    {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Invoke)(
                windows_core::Interface::as_raw(self),
                sender.param().abi(),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Name(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommand>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Name)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Id(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommand>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Id)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Icon(&self) -> windows_core::Result<IIconInfo> {
        let this = &windows_core::Interface::cast::<ICommand>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Icon)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for IInvokableCommand {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IInvokableCommand";
}
pub trait IInvokableCommand_Impl: ICommand_Impl + INotifyPropChanged_Impl {
    fn Invoke(
        &self,
        sender: windows_core::Ref<windows_core::IInspectable>,
    ) -> windows_core::Result<ICommandResult>;
}
impl IInvokableCommand_Vtbl {
    pub const fn new<Identity: IInvokableCommand_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Invoke<Identity: IInvokableCommand_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            sender: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IInvokableCommand_Impl::Invoke(this, core::mem::transmute_copy(&sender)) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Invoke: Invoke::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IInvokableCommand as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IInvokableCommand_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Invoke: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IItemsChangedEventArgs,
    IItemsChangedEventArgs_Vtbl,
    0x423141b0_0987_5f7e_be8a_3d75c4c8db3c,
    b"Microsoft.CommandPalette.Extensions.IItemsChangedEventArgs"
);
windows_core::imp::interface_hierarchy!(
    IItemsChangedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IItemsChangedEventArgs {
    pub fn TotalItems(&self) -> windows_core::Result<i32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TotalItems)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeName for IItemsChangedEventArgs {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IItemsChangedEventArgs";
}
pub trait IItemsChangedEventArgs_Impl: windows_core::IUnknownImpl {
    fn TotalItems(&self) -> windows_core::Result<i32>;
}
impl IItemsChangedEventArgs_Vtbl {
    pub const fn new<Identity: IItemsChangedEventArgs_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn TotalItems<
            Identity: IItemsChangedEventArgs_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut i32,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IItemsChangedEventArgs_Impl::TotalItems(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            TotalItems: TotalItems::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IItemsChangedEventArgs as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IItemsChangedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub TotalItems:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut i32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ILabelRun,
    ILabelRun_Vtbl,
    0x94d5744e_7368_5d84_8d8b_b1dad3f3afad,
    b"Microsoft.CommandPalette.Extensions.ILabelRun"
);
windows_core::imp::interface_hierarchy!(
    ILabelRun,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(ILabelRun, INotifyPropChanged, IParameterRun);
impl ILabelRun {
    pub fn Text(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Text)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for ILabelRun {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.ILabelRun";
}
pub trait ILabelRun_Impl: INotifyPropChanged_Impl + IParameterRun_Impl {
    fn Text(&self) -> windows_core::Result<windows_core::HSTRING>;
}
impl ILabelRun_Vtbl {
    pub const fn new<Identity: ILabelRun_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Text<Identity: ILabelRun_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ILabelRun_Impl::Text(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Text: Text::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<ILabelRun as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct ILabelRun_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Text: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IListItem,
    IListItem_Vtbl,
    0xf285c8e4_011f_506d_ac39_0e831d06787d,
    b"Microsoft.CommandPalette.Extensions.IListItem"
);
windows_core::imp::interface_hierarchy!(
    IListItem,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IListItem, ICommandItem, INotifyPropChanged);
impl IListItem {
    pub fn Tags(&self) -> windows_core::Result<windows_core::Array<ITag>> {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).Tags)(
                windows_core::Interface::as_raw(self),
                &mut result_size__,
                &mut result__,
            )
            .map(|| windows_core::Array::<ITag>::from_raw_parts(result__.cast(), result_size__))
        }
    }
    pub fn Details(&self) -> windows_core::Result<IDetails> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Details)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Section(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Section)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn TextToSuggest(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).TextToSuggest)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Command(&self) -> windows_core::Result<ICommand> {
        let this = &windows_core::Interface::cast::<ICommandItem>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Command)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn MoreCommands(&self) -> windows_core::Result<windows_core::Array<IContextItem>> {
        let this = &windows_core::Interface::cast::<ICommandItem>(self)?;
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(this).MoreCommands)(
                windows_core::Interface::as_raw(this),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<IContextItem>::from_raw_parts(result__.cast(), result_size__)
            })
        }
    }
    pub fn Icon(&self) -> windows_core::Result<IIconInfo> {
        let this = &windows_core::Interface::cast::<ICommandItem>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Icon)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Title(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommandItem>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Title)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Subtitle(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommandItem>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Subtitle)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for IListItem {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IListItem";
}
pub trait IListItem_Impl: ICommandItem_Impl + INotifyPropChanged_Impl {
    fn Tags(&self) -> windows_core::Result<windows_core::Array<ITag>>;
    fn Details(&self) -> windows_core::Result<IDetails>;
    fn Section(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn TextToSuggest(&self) -> windows_core::Result<windows_core::HSTRING>;
}
impl IListItem_Vtbl {
    pub const fn new<Identity: IListItem_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Tags<Identity: IListItem_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result_size__: *mut u32,
            result__: *mut *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IListItem_Impl::Tags(this) {
                    Ok(ok__) => {
                        let (ok_data__, ok_data_len__) = ok__.into_abi();
                        result__.write(ok_data__.cast());
                        result_size__.write(ok_data_len__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        result_size__.write(0);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Details<Identity: IListItem_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IListItem_Impl::Details(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Section<Identity: IListItem_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IListItem_Impl::Section(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn TextToSuggest<Identity: IListItem_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IListItem_Impl::TextToSuggest(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Tags: Tags::<Identity, OFFSET>,
            Details: Details::<Identity, OFFSET>,
            Section: Section::<Identity, OFFSET>,
            TextToSuggest: TextToSuggest::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IListItem as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IListItem_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Tags: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Details: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Section: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub TextToSuggest: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IListPage,
    IListPage_Vtbl,
    0xf5245402_f543_5753_bbc5_fe1fbac8e55a,
    b"Microsoft.CommandPalette.Extensions.IListPage"
);
windows_core::imp::interface_hierarchy!(
    IListPage,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    IListPage,
    ICommand,
    INotifyItemsChanged,
    INotifyPropChanged,
    IPage
);
impl IListPage {
    pub fn SearchText(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).SearchText)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn PlaceholderText(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PlaceholderText)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn ShowDetails(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ShowDetails)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Filters(&self) -> windows_core::Result<IFilters> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Filters)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GridProperties(&self) -> windows_core::Result<IGridProperties> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).GridProperties)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn HasMoreItems(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).HasMoreItems)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn EmptyContent(&self) -> windows_core::Result<ICommandItem> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).EmptyContent)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetItems(&self) -> windows_core::Result<windows_core::Array<IListItem>> {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).GetItems)(
                windows_core::Interface::as_raw(self),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<IListItem>::from_raw_parts(result__.cast(), result_size__)
            })
        }
    }
    pub fn LoadMore(&self) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).LoadMore)(windows_core::Interface::as_raw(self))
                .ok()
        }
    }
    pub fn Name(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommand>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Name)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Id(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommand>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Id)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Icon(&self) -> windows_core::Result<IIconInfo> {
        let this = &windows_core::Interface::cast::<ICommand>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Icon)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn ItemsChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IItemsChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyItemsChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IItemsChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).ItemsChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveItemsChanged,
            ))
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
    pub fn Title(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<IPage>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Title)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn IsLoading(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IPage>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsLoading)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn AccentColor(&self) -> windows_core::Result<OptionalColor> {
        let this = &windows_core::Interface::cast::<IPage>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AccentColor)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeName for IListPage {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IListPage";
}
pub trait IListPage_Impl:
    ICommand_Impl + INotifyItemsChanged_Impl + INotifyPropChanged_Impl + IPage_Impl
{
    fn SearchText(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn PlaceholderText(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn ShowDetails(&self) -> windows_core::Result<bool>;
    fn Filters(&self) -> windows_core::Result<IFilters>;
    fn GridProperties(&self) -> windows_core::Result<IGridProperties>;
    fn HasMoreItems(&self) -> windows_core::Result<bool>;
    fn EmptyContent(&self) -> windows_core::Result<ICommandItem>;
    fn GetItems(&self) -> windows_core::Result<windows_core::Array<IListItem>>;
    fn LoadMore(&self) -> windows_core::Result<()>;
}
impl IListPage_Vtbl {
    pub const fn new<Identity: IListPage_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn SearchText<Identity: IListPage_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IListPage_Impl::SearchText(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn PlaceholderText<Identity: IListPage_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IListPage_Impl::PlaceholderText(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn ShowDetails<Identity: IListPage_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut bool,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IListPage_Impl::ShowDetails(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Filters<Identity: IListPage_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IListPage_Impl::Filters(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn GridProperties<Identity: IListPage_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IListPage_Impl::GridProperties(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn HasMoreItems<Identity: IListPage_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut bool,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IListPage_Impl::HasMoreItems(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn EmptyContent<Identity: IListPage_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IListPage_Impl::EmptyContent(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn GetItems<Identity: IListPage_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result_size__: *mut u32,
            result__: *mut *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IListPage_Impl::GetItems(this) {
                    Ok(ok__) => {
                        let (ok_data__, ok_data_len__) = ok__.into_abi();
                        result__.write(ok_data__.cast());
                        result_size__.write(ok_data_len__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        result_size__.write(0);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn LoadMore<Identity: IListPage_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IListPage_Impl::LoadMore(this).into()
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            SearchText: SearchText::<Identity, OFFSET>,
            PlaceholderText: PlaceholderText::<Identity, OFFSET>,
            ShowDetails: ShowDetails::<Identity, OFFSET>,
            Filters: Filters::<Identity, OFFSET>,
            GridProperties: GridProperties::<Identity, OFFSET>,
            HasMoreItems: HasMoreItems::<Identity, OFFSET>,
            EmptyContent: EmptyContent::<Identity, OFFSET>,
            GetItems: GetItems::<Identity, OFFSET>,
            LoadMore: LoadMore::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IListPage as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IListPage_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub SearchText: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub PlaceholderText: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub ShowDetails:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub Filters: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GridProperties: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub HasMoreItems:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub EmptyContent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetItems: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub LoadMore: unsafe extern "system" fn(*mut core::ffi::c_void) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ILogMessage,
    ILogMessage_Vtbl,
    0xb42639d0_3aed_5e2a_a06a_ccfec292e28d,
    b"Microsoft.CommandPalette.Extensions.ILogMessage"
);
windows_core::imp::interface_hierarchy!(
    ILogMessage,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl ILogMessage {
    pub fn State(&self) -> windows_core::Result<MessageState> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).State)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Message(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Message)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
}
impl windows_core::RuntimeName for ILogMessage {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.ILogMessage";
}
pub trait ILogMessage_Impl: windows_core::IUnknownImpl {
    fn State(&self) -> windows_core::Result<MessageState>;
    fn Message(&self) -> windows_core::Result<windows_core::HSTRING>;
}
impl ILogMessage_Vtbl {
    pub const fn new<Identity: ILogMessage_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn State<Identity: ILogMessage_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut MessageState,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ILogMessage_Impl::State(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Message<Identity: ILogMessage_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ILogMessage_Impl::Message(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            State: State::<Identity, OFFSET>,
            Message: Message::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<ILogMessage as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct ILogMessage_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub State: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut MessageState,
    ) -> windows_core::HRESULT,
    pub Message: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IMarkdownContent,
    IMarkdownContent_Vtbl,
    0x39523366_2952_56f7_801d_968783ba01a8,
    b"Microsoft.CommandPalette.Extensions.IMarkdownContent"
);
windows_core::imp::interface_hierarchy!(
    IMarkdownContent,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IMarkdownContent, IContent, INotifyPropChanged);
impl IMarkdownContent {
    pub fn Body(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Body)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for IMarkdownContent {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IMarkdownContent";
}
pub trait IMarkdownContent_Impl: IContent_Impl + INotifyPropChanged_Impl {
    fn Body(&self) -> windows_core::Result<windows_core::HSTRING>;
}
impl IMarkdownContent_Vtbl {
    pub const fn new<Identity: IMarkdownContent_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Body<Identity: IMarkdownContent_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IMarkdownContent_Impl::Body(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Body: Body::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IMarkdownContent as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IMarkdownContent_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Body: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IMediumGridLayout,
    IMediumGridLayout_Vtbl,
    0x7c45a48c_7a17_53d9_a0cd_9654cb13ccec,
    b"Microsoft.CommandPalette.Extensions.IMediumGridLayout"
);
windows_core::imp::interface_hierarchy!(
    IMediumGridLayout,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IMediumGridLayout, IGridProperties, INotifyPropChanged);
impl IMediumGridLayout {
    pub fn ShowTitle(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ShowTitle)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for IMediumGridLayout {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IMediumGridLayout";
}
pub trait IMediumGridLayout_Impl: IGridProperties_Impl + INotifyPropChanged_Impl {
    fn ShowTitle(&self) -> windows_core::Result<bool>;
}
impl IMediumGridLayout_Vtbl {
    pub const fn new<Identity: IMediumGridLayout_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn ShowTitle<
            Identity: IMediumGridLayout_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut bool,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IMediumGridLayout_Impl::ShowTitle(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            ShowTitle: ShowTitle::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IMediumGridLayout as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IMediumGridLayout_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ShowTitle:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    INotifyItemsChanged,
    INotifyItemsChanged_Vtbl,
    0x8957a585_f74f_5f15_a812_d4453d13e78d,
    b"Microsoft.CommandPalette.Extensions.INotifyItemsChanged"
);
windows_core::imp::interface_hierarchy!(
    INotifyItemsChanged,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl INotifyItemsChanged {
    pub fn ItemsChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IItemsChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler = <TypedEventHandler<windows_core::IInspectable, IItemsChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).ItemsChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemoveItemsChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for INotifyItemsChanged {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.INotifyItemsChanged";
}
pub trait INotifyItemsChanged_Impl: windows_core::IUnknownImpl {
    fn ItemsChanged(
        &self,
        handler: windows_core::Ref<
            TypedEventHandler<windows_core::IInspectable, IItemsChangedEventArgs>,
        >,
    ) -> windows_core::Result<i64>;
    fn RemoveItemsChanged(&self, token: i64) -> windows_core::Result<()>;
}
impl INotifyItemsChanged_Vtbl {
    pub const fn new<Identity: INotifyItemsChanged_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn ItemsChanged<
            Identity: INotifyItemsChanged_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            handler: *mut core::ffi::c_void,
            result__: *mut i64,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match INotifyItemsChanged_Impl::ItemsChanged(
                    this,
                    core::mem::transmute_copy(&handler),
                ) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn RemoveItemsChanged<
            Identity: INotifyItemsChanged_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            token: i64,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                INotifyItemsChanged_Impl::RemoveItemsChanged(this, token).into()
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            ItemsChanged: ItemsChanged::<Identity, OFFSET>,
            RemoveItemsChanged: RemoveItemsChanged::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<INotifyItemsChanged as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct INotifyItemsChanged_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub ItemsChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemoveItemsChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    INotifyPropChanged,
    INotifyPropChanged_Vtbl,
    0x4cd51ea8_4ff2_5de9_aa19_3293997c9131,
    b"Microsoft.CommandPalette.Extensions.INotifyPropChanged"
);
windows_core::imp::interface_hierarchy!(
    INotifyPropChanged,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl INotifyPropChanged {
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(self).PropChanged)(
                windows_core::Interface::as_raw(self),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                self.clone(),
                token__,
                windows_core::Interface::vtable(self).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for INotifyPropChanged {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.INotifyPropChanged";
}
pub trait INotifyPropChanged_Impl: windows_core::IUnknownImpl {
    fn PropChanged(
        &self,
        handler: windows_core::Ref<
            TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>,
        >,
    ) -> windows_core::Result<i64>;
    fn RemovePropChanged(&self, token: i64) -> windows_core::Result<()>;
}
impl INotifyPropChanged_Vtbl {
    pub const fn new<Identity: INotifyPropChanged_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn PropChanged<
            Identity: INotifyPropChanged_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            handler: *mut core::ffi::c_void,
            result__: *mut i64,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match INotifyPropChanged_Impl::PropChanged(
                    this,
                    core::mem::transmute_copy(&handler),
                ) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn RemovePropChanged<
            Identity: INotifyPropChanged_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            token: i64,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                INotifyPropChanged_Impl::RemovePropChanged(this, token).into()
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            PropChanged: PropChanged::<Identity, OFFSET>,
            RemovePropChanged: RemovePropChanged::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<INotifyPropChanged as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct INotifyPropChanged_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PropChanged: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
        *mut i64,
    ) -> windows_core::HRESULT,
    pub RemovePropChanged:
        unsafe extern "system" fn(*mut core::ffi::c_void, i64) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPage,
    IPage_Vtbl,
    0x6ce8b297_a600_57da_8656_32e950813546,
    b"Microsoft.CommandPalette.Extensions.IPage"
);
windows_core::imp::interface_hierarchy!(IPage, windows_core::IUnknown, windows_core::IInspectable);
windows_core::imp::required_hierarchy!(IPage, ICommand, INotifyPropChanged);
impl IPage {
    pub fn Title(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Title)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn IsLoading(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsLoading)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn AccentColor(&self) -> windows_core::Result<OptionalColor> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).AccentColor)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Name(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommand>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Name)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Id(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommand>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Id)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Icon(&self) -> windows_core::Result<IIconInfo> {
        let this = &windows_core::Interface::cast::<ICommand>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Icon)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for IPage {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IPage";
}
pub trait IPage_Impl: ICommand_Impl + INotifyPropChanged_Impl {
    fn Title(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn IsLoading(&self) -> windows_core::Result<bool>;
    fn AccentColor(&self) -> windows_core::Result<OptionalColor>;
}
impl IPage_Vtbl {
    pub const fn new<Identity: IPage_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Title<Identity: IPage_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IPage_Impl::Title(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn IsLoading<Identity: IPage_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut bool,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IPage_Impl::IsLoading(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn AccentColor<Identity: IPage_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut OptionalColor,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IPage_Impl::AccentColor(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Title: Title::<Identity, OFFSET>,
            IsLoading: IsLoading::<Identity, OFFSET>,
            AccentColor: AccentColor::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IPage as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IPage_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Title: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub IsLoading:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub AccentColor: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut OptionalColor,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IParameterRun,
    IParameterRun_Vtbl,
    0xa2590cc9_510c_4af7_b562_a6b56fe37f55,
    b"Microsoft.CommandPalette.Extensions.IParameterRun"
);
windows_core::imp::interface_hierarchy!(
    IParameterRun,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IParameterRun, INotifyPropChanged);
impl IParameterRun {
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for IParameterRun {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IParameterRun";
}
pub trait IParameterRun_Impl: INotifyPropChanged_Impl {}
impl IParameterRun_Vtbl {
    pub const fn new<Identity: IParameterRun_Impl, const OFFSET: isize>() -> Self {
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IParameterRun as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IParameterRun_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IParameterValueRun,
    IParameterValueRun_Vtbl,
    0xde4c0b4b_65b1_5805_b208_17b8b012e39d,
    b"Microsoft.CommandPalette.Extensions.IParameterValueRun"
);
windows_core::imp::interface_hierarchy!(
    IParameterValueRun,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IParameterValueRun, INotifyPropChanged, IParameterRun);
impl IParameterValueRun {
    pub fn PlaceholderText(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PlaceholderText)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn NeedsValue(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).NeedsValue)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for IParameterValueRun {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IParameterValueRun";
}
pub trait IParameterValueRun_Impl: INotifyPropChanged_Impl + IParameterRun_Impl {
    fn PlaceholderText(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn NeedsValue(&self) -> windows_core::Result<bool>;
}
impl IParameterValueRun_Vtbl {
    pub const fn new<Identity: IParameterValueRun_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn PlaceholderText<
            Identity: IParameterValueRun_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IParameterValueRun_Impl::PlaceholderText(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn NeedsValue<
            Identity: IParameterValueRun_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut bool,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IParameterValueRun_Impl::NeedsValue(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            PlaceholderText: PlaceholderText::<Identity, OFFSET>,
            NeedsValue: NeedsValue::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IParameterValueRun as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IParameterValueRun_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PlaceholderText: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub NeedsValue:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IParametersPage,
    IParametersPage_Vtbl,
    0x43de5afa_7932_5bf4_86b1_26c9d9d7100e,
    b"Microsoft.CommandPalette.Extensions.IParametersPage"
);
windows_core::imp::interface_hierarchy!(
    IParametersPage,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IParametersPage, ICommand, INotifyPropChanged, IPage);
impl IParametersPage {
    pub fn Parameters(&self) -> windows_core::Result<windows_core::Array<IParameterRun>> {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).Parameters)(
                windows_core::Interface::as_raw(self),
                &mut result_size__,
                &mut result__,
            )
            .map(|| {
                windows_core::Array::<IParameterRun>::from_raw_parts(result__.cast(), result_size__)
            })
        }
    }
    pub fn Command(&self) -> windows_core::Result<IListItem> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Command)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Name(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommand>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Name)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Id(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<ICommand>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Id)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Icon(&self) -> windows_core::Result<IIconInfo> {
        let this = &windows_core::Interface::cast::<ICommand>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Icon)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
    pub fn Title(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<IPage>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Title)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn IsLoading(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IPage>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).IsLoading)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn AccentColor(&self) -> windows_core::Result<OptionalColor> {
        let this = &windows_core::Interface::cast::<IPage>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).AccentColor)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeName for IParametersPage {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IParametersPage";
}
pub trait IParametersPage_Impl: ICommand_Impl + INotifyPropChanged_Impl + IPage_Impl {
    fn Parameters(&self) -> windows_core::Result<windows_core::Array<IParameterRun>>;
    fn Command(&self) -> windows_core::Result<IListItem>;
}
impl IParametersPage_Vtbl {
    pub const fn new<Identity: IParametersPage_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Parameters<
            Identity: IParametersPage_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result_size__: *mut u32,
            result__: *mut *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IParametersPage_Impl::Parameters(this) {
                    Ok(ok__) => {
                        let (ok_data__, ok_data_len__) = ok__.into_abi();
                        result__.write(ok_data__.cast());
                        result_size__.write(ok_data_len__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        result_size__.write(0);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Command<Identity: IParametersPage_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IParametersPage_Impl::Command(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Parameters: Parameters::<Identity, OFFSET>,
            Command: Command::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IParametersPage as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IParametersPage_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Parameters: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Command: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPlainTextContent,
    IPlainTextContent_Vtbl,
    0x66598154_1c5c_559e_9d88_73508794c3f5,
    b"Microsoft.CommandPalette.Extensions.IPlainTextContent"
);
windows_core::imp::interface_hierarchy!(
    IPlainTextContent,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IPlainTextContent, IContent, INotifyPropChanged);
impl IPlainTextContent {
    pub fn Text(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Text)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn FontFamily(&self) -> windows_core::Result<FontFamily> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).FontFamily)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn WrapWords(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).WrapWords)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for IPlainTextContent {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IPlainTextContent";
}
pub trait IPlainTextContent_Impl: IContent_Impl + INotifyPropChanged_Impl {
    fn Text(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn FontFamily(&self) -> windows_core::Result<FontFamily>;
    fn WrapWords(&self) -> windows_core::Result<bool>;
}
impl IPlainTextContent_Vtbl {
    pub const fn new<Identity: IPlainTextContent_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Text<Identity: IPlainTextContent_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IPlainTextContent_Impl::Text(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn FontFamily<
            Identity: IPlainTextContent_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut FontFamily,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IPlainTextContent_Impl::FontFamily(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn WrapWords<
            Identity: IPlainTextContent_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut bool,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IPlainTextContent_Impl::WrapWords(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Text: Text::<Identity, OFFSET>,
            FontFamily: FontFamily::<Identity, OFFSET>,
            WrapWords: WrapWords::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IPlainTextContent as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IPlainTextContent_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Text: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub FontFamily:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut FontFamily) -> windows_core::HRESULT,
    pub WrapWords:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IProgressState,
    IProgressState_Vtbl,
    0xb2460bc0_f693_50dd_8716_0a3455f9274d,
    b"Microsoft.CommandPalette.Extensions.IProgressState"
);
windows_core::imp::interface_hierarchy!(
    IProgressState,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IProgressState, INotifyPropChanged);
impl IProgressState {
    pub fn IsIndeterminate(&self) -> windows_core::Result<bool> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).IsIndeterminate)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ProgressPercent(&self) -> windows_core::Result<u32> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ProgressPercent)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for IProgressState {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IProgressState";
}
pub trait IProgressState_Impl: INotifyPropChanged_Impl {
    fn IsIndeterminate(&self) -> windows_core::Result<bool>;
    fn ProgressPercent(&self) -> windows_core::Result<u32>;
}
impl IProgressState_Vtbl {
    pub const fn new<Identity: IProgressState_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn IsIndeterminate<
            Identity: IProgressState_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut bool,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IProgressState_Impl::IsIndeterminate(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn ProgressPercent<
            Identity: IProgressState_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut u32,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IProgressState_Impl::ProgressPercent(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            IsIndeterminate: IsIndeterminate::<Identity, OFFSET>,
            ProgressPercent: ProgressPercent::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IProgressState as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IProgressState_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub IsIndeterminate:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut bool) -> windows_core::HRESULT,
    pub ProgressPercent:
        unsafe extern "system" fn(*mut core::ffi::c_void, *mut u32) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IPropChangedEventArgs,
    IPropChangedEventArgs_Vtbl,
    0xbe8d0ccb_ec4b_5003_b564_1977dccd4938,
    b"Microsoft.CommandPalette.Extensions.IPropChangedEventArgs"
);
windows_core::imp::interface_hierarchy!(
    IPropChangedEventArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
impl IPropChangedEventArgs {
    pub fn PropertyName(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).PropertyName)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
}
impl windows_core::RuntimeName for IPropChangedEventArgs {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IPropChangedEventArgs";
}
pub trait IPropChangedEventArgs_Impl: windows_core::IUnknownImpl {
    fn PropertyName(&self) -> windows_core::Result<windows_core::HSTRING>;
}
impl IPropChangedEventArgs_Vtbl {
    pub const fn new<Identity: IPropChangedEventArgs_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn PropertyName<
            Identity: IPropChangedEventArgs_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IPropChangedEventArgs_Impl::PropertyName(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            PropertyName: PropertyName::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IPropChangedEventArgs as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IPropChangedEventArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub PropertyName: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IRandomAccessStreamReference,
    IRandomAccessStreamReference_Vtbl,
    0x33ee3134_1dd6_4e3a_8067_d1c162e8642b,
    b"Windows.Storage.Streams.IRandomAccessStreamReference"
);
windows_core::imp::interface_hierarchy!(
    IRandomAccessStreamReference,
    windows_core::IUnknown,
    windows_core::IInspectable
);
#[repr(C)]
pub struct IRandomAccessStreamReference_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ISeparatorContextItem,
    ISeparatorContextItem_Vtbl,
    0x924a87fc_32fe_4471_9156_84b3b30275a6,
    b"Microsoft.CommandPalette.Extensions.ISeparatorContextItem"
);
windows_core::imp::interface_hierarchy!(
    ISeparatorContextItem,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(ISeparatorContextItem, IContextItem);
impl windows_core::RuntimeName for ISeparatorContextItem {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.ISeparatorContextItem";
}
pub trait ISeparatorContextItem_Impl: IContextItem_Impl {}
impl ISeparatorContextItem_Vtbl {
    pub const fn new<Identity: ISeparatorContextItem_Impl, const OFFSET: isize>() -> Self {
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<ISeparatorContextItem as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct ISeparatorContextItem_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ISeparatorFilterItem,
    ISeparatorFilterItem_Vtbl,
    0x0a923c7f_5b7b_431d_9898_3c8c841d02ed,
    b"Microsoft.CommandPalette.Extensions.ISeparatorFilterItem"
);
windows_core::imp::interface_hierarchy!(
    ISeparatorFilterItem,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(ISeparatorFilterItem, IFilterItem);
impl windows_core::RuntimeName for ISeparatorFilterItem {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.ISeparatorFilterItem";
}
pub trait ISeparatorFilterItem_Impl: IFilterItem_Impl {}
impl ISeparatorFilterItem_Vtbl {
    pub const fn new<Identity: ISeparatorFilterItem_Impl, const OFFSET: isize>() -> Self {
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<ISeparatorFilterItem as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct ISeparatorFilterItem_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    ISmallGridLayout,
    ISmallGridLayout_Vtbl,
    0x05914d59_6ecb_4992_9cf2_5982b5120a26,
    b"Microsoft.CommandPalette.Extensions.ISmallGridLayout"
);
windows_core::imp::interface_hierarchy!(
    ISmallGridLayout,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(ISmallGridLayout, IGridProperties, INotifyPropChanged);
impl ISmallGridLayout {
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for ISmallGridLayout {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.ISmallGridLayout";
}
pub trait ISmallGridLayout_Impl: IGridProperties_Impl + INotifyPropChanged_Impl {}
impl ISmallGridLayout_Vtbl {
    pub const fn new<Identity: ISmallGridLayout_Impl, const OFFSET: isize>() -> Self {
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<ISmallGridLayout as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct ISmallGridLayout_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
windows_core::imp::define_winrt_interface!(
    IStatusMessage,
    IStatusMessage_Vtbl,
    0x503f6730_5d75_5932_90e1_c48565e1243c,
    b"Microsoft.CommandPalette.Extensions.IStatusMessage"
);
windows_core::imp::interface_hierarchy!(
    IStatusMessage,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IStatusMessage, INotifyPropChanged);
impl IStatusMessage {
    pub fn State(&self) -> windows_core::Result<MessageState> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).State)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Progress(&self) -> windows_core::Result<IProgressState> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Progress)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Message(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Message)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for IStatusMessage {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IStatusMessage";
}
pub trait IStatusMessage_Impl: INotifyPropChanged_Impl {
    fn State(&self) -> windows_core::Result<MessageState>;
    fn Progress(&self) -> windows_core::Result<IProgressState>;
    fn Message(&self) -> windows_core::Result<windows_core::HSTRING>;
}
impl IStatusMessage_Vtbl {
    pub const fn new<Identity: IStatusMessage_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn State<Identity: IStatusMessage_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut MessageState,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IStatusMessage_Impl::State(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Progress<Identity: IStatusMessage_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IStatusMessage_Impl::Progress(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Message<Identity: IStatusMessage_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IStatusMessage_Impl::Message(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            State: State::<Identity, OFFSET>,
            Progress: Progress::<Identity, OFFSET>,
            Message: Message::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IStatusMessage as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IStatusMessage_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub State: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut MessageState,
    ) -> windows_core::HRESULT,
    pub Progress: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Message: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IStringParameterRun,
    IStringParameterRun_Vtbl,
    0x8b411fcc_1922_515c_b78f_532e2677ddea,
    b"Microsoft.CommandPalette.Extensions.IStringParameterRun"
);
windows_core::imp::interface_hierarchy!(
    IStringParameterRun,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    IStringParameterRun,
    INotifyPropChanged,
    IParameterRun,
    IParameterValueRun
);
impl IStringParameterRun {
    pub fn Text(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Text)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn SetText(&self, value: &windows_core::HSTRING) -> windows_core::Result<()> {
        unsafe {
            (windows_core::Interface::vtable(self).SetText)(
                windows_core::Interface::as_raw(self),
                core::mem::transmute_copy(value),
            )
            .ok()
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
    pub fn PlaceholderText(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<IParameterValueRun>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).PlaceholderText)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn NeedsValue(&self) -> windows_core::Result<bool> {
        let this = &windows_core::Interface::cast::<IParameterValueRun>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).NeedsValue)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| result__)
        }
    }
}
impl windows_core::RuntimeName for IStringParameterRun {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IStringParameterRun";
}
pub trait IStringParameterRun_Impl:
    INotifyPropChanged_Impl + IParameterRun_Impl + IParameterValueRun_Impl
{
    fn Text(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn SetText(&self, value: &windows_core::HSTRING) -> windows_core::Result<()>;
}
impl IStringParameterRun_Vtbl {
    pub const fn new<Identity: IStringParameterRun_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Text<Identity: IStringParameterRun_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IStringParameterRun_Impl::Text(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn SetText<
            Identity: IStringParameterRun_Impl,
            const OFFSET: isize,
        >(
            this: *mut core::ffi::c_void,
            value: *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                IStringParameterRun_Impl::SetText(this, &*(&raw const value).cast()).into()
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Text: Text::<Identity, OFFSET>,
            SetText: SetText::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IStringParameterRun as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IStringParameterRun_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Text: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub SetText: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ITag,
    ITag_Vtbl,
    0x580386ef_4197_5ff0_99f7_fdf82d5748ec,
    b"Microsoft.CommandPalette.Extensions.ITag"
);
windows_core::imp::interface_hierarchy!(ITag, windows_core::IUnknown, windows_core::IInspectable);
impl ITag {
    pub fn Icon(&self) -> windows_core::Result<IIconInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Icon)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Text(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Text)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Foreground(&self) -> windows_core::Result<OptionalColor> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Foreground)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn Background(&self) -> windows_core::Result<OptionalColor> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Background)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| result__)
        }
    }
    pub fn ToolTip(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).ToolTip)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
}
impl windows_core::RuntimeName for ITag {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.ITag";
}
pub trait ITag_Impl: windows_core::IUnknownImpl {
    fn Icon(&self) -> windows_core::Result<IIconInfo>;
    fn Text(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn Foreground(&self) -> windows_core::Result<OptionalColor>;
    fn Background(&self) -> windows_core::Result<OptionalColor>;
    fn ToolTip(&self) -> windows_core::Result<windows_core::HSTRING>;
}
impl ITag_Vtbl {
    pub const fn new<Identity: ITag_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Icon<Identity: ITag_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ITag_Impl::Icon(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Text<Identity: ITag_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ITag_Impl::Text(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Foreground<Identity: ITag_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut OptionalColor,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ITag_Impl::Foreground(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Background<Identity: ITag_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut OptionalColor,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ITag_Impl::Background(this) {
                    Ok(ok__) => {
                        result__.write(ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn ToolTip<Identity: ITag_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ITag_Impl::ToolTip(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Icon: Icon::<Identity, OFFSET>,
            Text: Text::<Identity, OFFSET>,
            Foreground: Foreground::<Identity, OFFSET>,
            Background: Background::<Identity, OFFSET>,
            ToolTip: ToolTip::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<ITag as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct ITag_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Icon: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Text: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Foreground: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut OptionalColor,
    ) -> windows_core::HRESULT,
    pub Background: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut OptionalColor,
    ) -> windows_core::HRESULT,
    pub ToolTip: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IToastArgs,
    IToastArgs_Vtbl,
    0xfd301069_8386_52f5_a56c_6c7ce453b34e,
    b"Microsoft.CommandPalette.Extensions.IToastArgs"
);
windows_core::imp::interface_hierarchy!(
    IToastArgs,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IToastArgs, ICommandResultArgs);
impl IToastArgs {
    pub fn Message(&self) -> windows_core::Result<windows_core::HSTRING> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Message)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Result(&self) -> windows_core::Result<ICommandResult> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Result)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeName for IToastArgs {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IToastArgs";
}
pub trait IToastArgs_Impl: ICommandResultArgs_Impl {
    fn Message(&self) -> windows_core::Result<windows_core::HSTRING>;
    fn Result(&self) -> windows_core::Result<ICommandResult>;
}
impl IToastArgs_Vtbl {
    pub const fn new<Identity: IToastArgs_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Message<Identity: IToastArgs_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IToastArgs_Impl::Message(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Result<Identity: IToastArgs_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IToastArgs_Impl::Result(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Message: Message::<Identity, OFFSET>,
            Result: Result::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IToastArgs as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IToastArgs_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Message: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Result: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IToastArgs2,
    IToastArgs2_Vtbl,
    0x216c77ab_a5b6_5fc2_b944_57c34707cfac,
    b"Microsoft.CommandPalette.Extensions.IToastArgs2"
);
windows_core::imp::interface_hierarchy!(
    IToastArgs2,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(IToastArgs2, ICommandResultArgs, IToastArgs);
impl IToastArgs2 {
    pub fn Icon(&self) -> windows_core::Result<IIconInfo> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Icon)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Command(&self) -> windows_core::Result<ICommand> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).Command)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn Message(&self) -> windows_core::Result<windows_core::HSTRING> {
        let this = &windows_core::Interface::cast::<IToastArgs>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Message)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .map(|| core::mem::transmute(result__))
        }
    }
    pub fn Result(&self) -> windows_core::Result<ICommandResult> {
        let this = &windows_core::Interface::cast::<IToastArgs>(self)?;
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(this).Result)(
                windows_core::Interface::as_raw(this),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
}
impl windows_core::RuntimeName for IToastArgs2 {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.IToastArgs2";
}
pub trait IToastArgs2_Impl: ICommandResultArgs_Impl + IToastArgs_Impl {
    fn Icon(&self) -> windows_core::Result<IIconInfo>;
    fn Command(&self) -> windows_core::Result<ICommand>;
}
impl IToastArgs2_Vtbl {
    pub const fn new<Identity: IToastArgs2_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn Icon<Identity: IToastArgs2_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IToastArgs2_Impl::Icon(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn Command<Identity: IToastArgs2_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match IToastArgs2_Impl::Command(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            Icon: Icon::<Identity, OFFSET>,
            Command: Command::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<IToastArgs2 as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct IToastArgs2_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub Icon: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub Command: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    ITreeContent,
    ITreeContent_Vtbl,
    0xf08d59c3_1ed8_5e9b_85df_1798ce4be423,
    b"Microsoft.CommandPalette.Extensions.ITreeContent"
);
windows_core::imp::interface_hierarchy!(
    ITreeContent,
    windows_core::IUnknown,
    windows_core::IInspectable
);
windows_core::imp::required_hierarchy!(
    ITreeContent,
    IContent,
    INotifyItemsChanged,
    INotifyPropChanged
);
impl ITreeContent {
    pub fn RootContent(&self) -> windows_core::Result<IContent> {
        unsafe {
            let mut result__ = core::mem::zeroed();
            (windows_core::Interface::vtable(self).RootContent)(
                windows_core::Interface::as_raw(self),
                &mut result__,
            )
            .and_then(|| windows_core::imp::from_abi(result__))
        }
    }
    pub fn GetChildren(&self) -> windows_core::Result<windows_core::Array<IContent>> {
        unsafe {
            let mut result__ = core::ptr::null_mut();
            let mut result_size__ = 0;
            (windows_core::Interface::vtable(self).GetChildren)(
                windows_core::Interface::as_raw(self),
                &mut result_size__,
                &mut result__,
            )
            .map(|| windows_core::Array::<IContent>::from_raw_parts(result__.cast(), result_size__))
        }
    }
    pub fn ItemsChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IItemsChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyItemsChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IItemsChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).ItemsChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemoveItemsChanged,
            ))
        }
    }
    pub fn PropChanged<F>(&self, handler: F) -> windows_core::Result<windows_core::EventRevoker>
    where
        F: Fn(
                windows_core::Ref<windows_core::IInspectable>,
                windows_core::Ref<IPropChangedEventArgs>,
            ) + Send
            + Sync
            + 'static,
    {
        let this = &windows_core::Interface::cast::<INotifyPropChanged>(self)?;
        let handler = <TypedEventHandler<windows_core::IInspectable, IPropChangedEventArgs>>::new(
            move |a0, a1| {
                handler(a0, a1);
                Ok(())
            },
        );
        unsafe {
            let mut result__ = core::mem::zeroed();
            let token__ = (windows_core::Interface::vtable(this).PropChanged)(
                windows_core::Interface::as_raw(this),
                windows_core::Interface::as_raw(&handler),
                &mut result__,
            )
            .map(|| result__)?;
            Ok(windows_core::EventRevoker::new(
                this.clone(),
                token__,
                windows_core::Interface::vtable(this).RemovePropChanged,
            ))
        }
    }
}
impl windows_core::RuntimeName for ITreeContent {
    const NAME: &'static str = "Microsoft.CommandPalette.Extensions.ITreeContent";
}
pub trait ITreeContent_Impl:
    IContent_Impl + INotifyItemsChanged_Impl + INotifyPropChanged_Impl
{
    fn RootContent(&self) -> windows_core::Result<IContent>;
    fn GetChildren(&self) -> windows_core::Result<windows_core::Array<IContent>>;
}
impl ITreeContent_Vtbl {
    pub const fn new<Identity: ITreeContent_Impl, const OFFSET: isize>() -> Self {
        unsafe extern "system" fn RootContent<Identity: ITreeContent_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result__: *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ITreeContent_Impl::RootContent(this) {
                    Ok(ok__) => {
                        core::ptr::write(result__.cast(), ok__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        err.into()
                    }
                }
            }
        }
        unsafe extern "system" fn GetChildren<Identity: ITreeContent_Impl, const OFFSET: isize>(
            this: *mut core::ffi::c_void,
            result_size__: *mut u32,
            result__: *mut *mut *mut core::ffi::c_void,
        ) -> windows_core::HRESULT {
            unsafe {
                let this: &Identity =
                    &*((this as *const *const ()).offset(OFFSET) as *const Identity);
                match ITreeContent_Impl::GetChildren(this) {
                    Ok(ok__) => {
                        let (ok_data__, ok_data_len__) = ok__.into_abi();
                        result__.write(ok_data__.cast());
                        result_size__.write(ok_data_len__);
                        windows_core::HRESULT(0)
                    }
                    Err(err) => {
                        result__.write_bytes(0, 1);
                        result_size__.write(0);
                        err.into()
                    }
                }
            }
        }
        Self {
            base__: windows_core::IInspectable_Vtbl::new::<Identity, OFFSET>(),
            RootContent: RootContent::<Identity, OFFSET>,
            GetChildren: GetChildren::<Identity, OFFSET>,
        }
    }
    pub fn matches(iid: &windows_core::GUID) -> bool {
        iid == &<ITreeContent as windows_core::Interface>::IID
    }
}
#[repr(C)]
pub struct ITreeContent_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
    pub RootContent: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
    pub GetChildren: unsafe extern "system" fn(
        *mut core::ffi::c_void,
        *mut u32,
        *mut *mut *mut core::ffi::c_void,
    ) -> windows_core::HRESULT,
}
windows_core::imp::define_winrt_interface!(
    IUriRuntimeClass,
    IUriRuntimeClass_Vtbl,
    0x9e365e57_48b2_4160_956f_c7385120bbfc,
    b"Windows.Foundation.IUriRuntimeClass"
);
#[repr(C)]
pub struct IUriRuntimeClass_Vtbl {
    pub base__: windows_core::IInspectable_Vtbl,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct KeyChord {
    pub Modifiers: VirtualKeyModifiers,
    pub Vkey: i32,
    pub ScanCode: i32,
}
impl windows_core::imp::TypeKind for KeyChord {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for KeyChord {
    const SIGNATURE : windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice (b"struct(Microsoft.CommandPalette.Extensions.KeyChord;enum(Windows.System.VirtualKeyModifiers;u4);i4;i4)") ;
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Microsoft.CommandPalette.Extensions.KeyChord");
}
pub type LPDWORD = *mut u32;
pub type LPUNKNOWN = windows_core::IUnknown;
pub type LPVOID = *mut core::ffi::c_void;
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct MessageState(pub i32);
impl MessageState {
    pub const Info: Self = Self(0);
    pub const Success: Self = Self(1);
    pub const Warning: Self = Self(2);
    pub const Error: Self = Self(3);
}
impl windows_core::imp::TypeKind for MessageState {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for MessageState {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.CommandPalette.Extensions.MessageState;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.CommandPalette.Extensions.MessageState",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct NavigationMode(pub i32);
impl NavigationMode {
    pub const Push: Self = Self(0);
    pub const GoBack: Self = Self(1);
    pub const GoHome: Self = Self(2);
}
impl windows_core::imp::TypeKind for NavigationMode {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for NavigationMode {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.CommandPalette.Extensions.NavigationMode;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.CommandPalette.Extensions.NavigationMode",
    );
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct OptionalColor {
    pub HasValue: bool,
    pub Color: Color,
}
impl windows_core::imp::TypeKind for OptionalColor {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for OptionalColor {
    const SIGNATURE : windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice (b"struct(Microsoft.CommandPalette.Extensions.OptionalColor;b1;struct(Microsoft.CommandPalette.Extensions.Color;u1;u1;u1;u1))") ;
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.CommandPalette.Extensions.OptionalColor",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ProviderType(pub i32);
impl ProviderType {
    pub const Commands: Self = Self(0);
}
impl windows_core::imp::TypeKind for ProviderType {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for ProviderType {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.CommandPalette.Extensions.ProviderType;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.CommandPalette.Extensions.ProviderType",
    );
}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct StatusContext(pub i32);
impl StatusContext {
    pub const Page: Self = Self(0);
    pub const Extension: Self = Self(1);
}
impl windows_core::imp::TypeKind for StatusContext {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for StatusContext {
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"enum(Microsoft.CommandPalette.Extensions.StatusContext;i4)",
    );
    const NAME: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::from_slice(
        b"Microsoft.CommandPalette.Extensions.StatusContext",
    );
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TypedEventHandler<TSender, TResult>(
    windows_core::IUnknown,
    core::marker::PhantomData<TSender>,
    core::marker::PhantomData<TResult>,
)
where
    TSender: windows_core::RuntimeType + 'static,
    TResult: windows_core::RuntimeType + 'static;
unsafe impl<
    TSender: windows_core::RuntimeType + 'static,
    TResult: windows_core::RuntimeType + 'static,
> windows_core::Interface for TypedEventHandler<TSender, TResult>
{
    type Vtable = TypedEventHandler_Vtbl<TSender, TResult>;
    const IID: windows_core::GUID =
        windows_core::GUID::from_signature(<Self as windows_core::RuntimeType>::SIGNATURE);
}
impl<TSender: windows_core::RuntimeType + 'static, TResult: windows_core::RuntimeType + 'static>
    windows_core::RuntimeType for TypedEventHandler<TSender, TResult>
{
    const SIGNATURE: windows_core::imp::ConstBuffer = windows_core::imp::ConstBuffer::new()
        .push_slice(b"pinterface({9de1c534-6ae1-11e0-84e1-18a905bcc53f}")
        .push_slice(b";")
        .push_other(TSender::SIGNATURE)
        .push_slice(b";")
        .push_other(TResult::SIGNATURE)
        .push_slice(b")");
}
impl<TSender: windows_core::RuntimeType + 'static, TResult: windows_core::RuntimeType + 'static>
    TypedEventHandler<TSender, TResult>
{
    pub fn new<
        F: Fn(windows_core::Ref<TSender>, windows_core::Ref<TResult>) -> windows_core::Result<()>
            + Send
            + Sync
            + 'static,
    >(
        invoke: F,
    ) -> Self {
        let com = windows_core::imp::DelegateBox::<Self, F>::new(
            &TypedEventHandlerBox::<TSender, TResult, F>::VTABLE,
            invoke,
        );
        unsafe { core::mem::transmute(windows_core::imp::box_new(com)) }
    }
    pub fn Invoke<P0, P1>(&self, sender: P0, args: P1) -> windows_core::Result<()>
    where
        P0: windows_core::Param<TSender>,
        P1: windows_core::Param<TResult>,
    {
        unsafe {
            (windows_core::Interface::vtable(self).Invoke)(
                windows_core::Interface::as_raw(self),
                sender.param().abi(),
                args.param().abi(),
            )
            .ok()
        }
    }
}
#[repr(C)]
pub struct TypedEventHandler_Vtbl<TSender, TResult>
where
    TSender: windows_core::RuntimeType + 'static,
    TResult: windows_core::RuntimeType + 'static,
{
    base__: windows_core::IUnknown_Vtbl,
    Invoke: unsafe extern "system" fn(
        this: *mut core::ffi::c_void,
        sender: windows_core::imp::AbiType<TSender>,
        args: windows_core::imp::AbiType<TResult>,
    ) -> windows_core::HRESULT,
    TSender: core::marker::PhantomData<TSender>,
    TResult: core::marker::PhantomData<TResult>,
}
struct TypedEventHandlerBox<
    TSender,
    TResult,
    F: Fn(windows_core::Ref<TSender>, windows_core::Ref<TResult>) -> windows_core::Result<()>
        + Send
        + Sync
        + 'static,
>(core::marker::PhantomData<(TSender, TResult, fn() -> F)>)
where
    TSender: windows_core::RuntimeType + 'static,
    TResult: windows_core::RuntimeType + 'static;
impl<
    TSender: windows_core::RuntimeType + 'static,
    TResult: windows_core::RuntimeType + 'static,
    F: Fn(windows_core::Ref<TSender>, windows_core::Ref<TResult>) -> windows_core::Result<()>
        + Send
        + Sync
        + 'static,
> TypedEventHandlerBox<TSender, TResult, F>
{
    const VTABLE : TypedEventHandler_Vtbl < TSender , TResult , > = TypedEventHandler_Vtbl::< TSender , TResult , > { base__ : windows_core::IUnknown_Vtbl { QueryInterface : windows_core::imp::DelegateBox::< TypedEventHandler < TSender , TResult > , F >::QueryInterface , AddRef : windows_core::imp::DelegateBox::< TypedEventHandler < TSender , TResult > , F >::AddRef , Release : windows_core::imp::DelegateBox::< TypedEventHandler < TSender , TResult > , F >::Release , } , Invoke : Self::Invoke , TSender : core::marker::PhantomData::< TSender > , TResult : core::marker::PhantomData::< TResult > } ;
    unsafe extern "system" fn Invoke(
        this: *mut core::ffi::c_void,
        sender: windows_core::imp::AbiType<TSender>,
        args: windows_core::imp::AbiType<TResult>,
    ) -> windows_core::HRESULT {
        unsafe {
            let this = &*(this as *mut *mut core::ffi::c_void
                as *mut windows_core::imp::DelegateBox<TypedEventHandler<TSender, TResult>, F>);
            (this.invoke)(
                core::mem::transmute_copy(&sender),
                core::mem::transmute_copy(&args),
            )
            .into()
        }
    }
}
#[repr(transparent)]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Uri(windows_core::IUnknown);
windows_core::imp::interface_hierarchy!(Uri, windows_core::IUnknown, windows_core::IInspectable);
impl windows_core::RuntimeType for Uri {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::for_class::<Self, IUriRuntimeClass>();
}
unsafe impl windows_core::Interface for Uri {
    type Vtable = <IUriRuntimeClass as windows_core::Interface>::Vtable;
    const IID: windows_core::GUID = <IUriRuntimeClass as windows_core::Interface>::IID;
    const INSPECTABLE: bool = true;
}
impl windows_core::RuntimeName for Uri {
    const NAME: &'static str = "Windows.Foundation.Uri";
}
unsafe impl Send for Uri {}
unsafe impl Sync for Uri {}
#[repr(transparent)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct VirtualKeyModifiers(pub u32);
impl VirtualKeyModifiers {
    pub const None: Self = Self(0);
    pub const Control: Self = Self(1);
    pub const Menu: Self = Self(2);
    pub const Shift: Self = Self(4);
    pub const Windows: Self = Self(8);
}
impl windows_core::imp::TypeKind for VirtualKeyModifiers {
    type TypeKind = windows_core::imp::CopyType;
}
impl windows_core::RuntimeType for VirtualKeyModifiers {
    const SIGNATURE: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"enum(Windows.System.VirtualKeyModifiers;u4)");
    const NAME: windows_core::imp::ConstBuffer =
        windows_core::imp::ConstBuffer::from_slice(b"Windows.System.VirtualKeyModifiers");
}
impl VirtualKeyModifiers {
    pub const fn contains(&self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}
impl core::ops::BitOr for VirtualKeyModifiers {
    type Output = Self;
    fn bitor(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}
impl core::ops::BitAnd for VirtualKeyModifiers {
    type Output = Self;
    fn bitand(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }
}
impl core::ops::BitOrAssign for VirtualKeyModifiers {
    fn bitor_assign(&mut self, other: Self) {
        self.0.bitor_assign(other.0);
    }
}
impl core::ops::BitAndAssign for VirtualKeyModifiers {
    fn bitand_assign(&mut self, other: Self) {
        self.0.bitand_assign(other.0);
    }
}
impl core::ops::Not for VirtualKeyModifiers {
    type Output = Self;
    fn not(self) -> Self {
        Self(self.0.not())
    }
}
