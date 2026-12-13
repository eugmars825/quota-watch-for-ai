//! Zero-dependency Windows `.res` icon embedder for MSVC builds.
//! Converts `assets/quota_watch_logo.ico` directly into a Win32 `.res` file
//! (`RT_ICON` + `RT_GROUP_ICON`) and links it into the final `.exe`.

use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    println!("cargo:rerun-if-changed=assets/quota_watch_logo.ico");
    println!("cargo:rerun-if-changed=assets/quota_watch_logo.png");

    let target_os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    if target_os != "windows" {
        return;
    }

    let ico_path = PathBuf::from("assets").join("quota_watch_logo.ico");
    let Ok(ico) = fs::read(&ico_path) else {
        println!("cargo:warning=Missing assets/quota_watch_logo.ico; skipping exe icon.");
        return;
    };
    if ico.len() < 6 {
        return;
    }

    let count = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    if count == 0 || ico.len() < 6 + count * 16 {
        return;
    }

    let mut res = Vec::new();
    // Standard 32-byte empty .res header
    append_resource(&mut res, 0, 0, 0, 0, &[]);

    let mut grp_data = Vec::with_capacity(6 + count * 14);
    grp_data.extend_from_slice(&0u16.to_le_bytes()); // idReserved
    grp_data.extend_from_slice(&1u16.to_le_bytes()); // idType = 1 (icon)
    grp_data.extend_from_slice(&(count as u16).to_le_bytes());

    for i in 0..count {
        let dir_off = 6 + i * 16;
        let bytes_in_res = u32::from_le_bytes([
            ico[dir_off + 8],
            ico[dir_off + 9],
            ico[dir_off + 10],
            ico[dir_off + 11],
        ]) as usize;
        let img_off = u32::from_le_bytes([
            ico[dir_off + 12],
            ico[dir_off + 13],
            ico[dir_off + 14],
            ico[dir_off + 15],
        ]) as usize;
        if img_off + bytes_in_res > ico.len() {
            continue;
        }
        let icon_id = (i + 1) as u16;
        let img_slice = &ico[img_off..img_off + bytes_in_res];

        // RT_ICON = 3
        append_resource(&mut res, 3, icon_id, 0x1010, 0x0409, img_slice);

        // GRPICONDIRENTRY (14 bytes: first 12 bytes of ICONDIRENTRY + u16 icon_id)
        grp_data.extend_from_slice(&ico[dir_off..dir_off + 12]);
        grp_data.extend_from_slice(&icon_id.to_le_bytes());
    }

    // RT_GROUP_ICON = 14, ID = 1
    append_resource(&mut res, 14, 1, 0x1030, 0x0409, &grp_data);

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR"));
    let res_path = out_dir.join("quota_watch_icon.res");
    fs::write(&res_path, &res).expect("write quota_watch_icon.res");

    println!("cargo:rustc-link-arg-bins={}", res_path.display());
}

fn append_resource(
    out: &mut Vec<u8>,
    res_type: u16,
    res_id: u16,
    mem_flags: u16,
    lang_id: u16,
    data: &[u8],
) {
    // Header size = 32 bytes for numeric type + numeric id
    out.extend_from_slice(&(data.len() as u32).to_le_bytes()); // DataSize
    out.extend_from_slice(&32u32.to_le_bytes()); // HeaderSize
    out.extend_from_slice(&0xFFFFu16.to_le_bytes());
    out.extend_from_slice(&res_type.to_le_bytes());
    out.extend_from_slice(&0xFFFFu16.to_le_bytes());
    out.extend_from_slice(&res_id.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // DataVersion
    out.extend_from_slice(&mem_flags.to_le_bytes()); // MemoryFlags
    out.extend_from_slice(&lang_id.to_le_bytes()); // LanguageId
    out.extend_from_slice(&0u32.to_le_bytes()); // Version
    out.extend_from_slice(&0u32.to_le_bytes()); // Characteristics
    out.extend_from_slice(data);
    while out.len() % 4 != 0 {
        out.push(0);
    }
}
