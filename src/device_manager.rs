use windows::{
    Win32::{
        Devices::FunctionDiscovery::PKEY_Device_FriendlyName, Media::Audio::*, System::Com::*
    }, core::*
};

pub fn get_output_devices() -> Result<()> {
    unsafe {
        CoInitializeEx(None, COINIT_MULTITHREADED).ok()?;

        let enumarator: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;

        let collection = enumarator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;

        let count = collection.GetCount()?;

        println!("Found {} output devices\n", count);

        for i in 0..count {
            let device = collection.Item(i)?;
            let props = device.OpenPropertyStore(STGM_READ)?;
            let prop = props.GetValue(&PKEY_Device_FriendlyName)?;
            let name = prop.to_string();
            println!("{}: {}", i, name);
        }
        CoUninitialize();
    }

    Ok(())
}