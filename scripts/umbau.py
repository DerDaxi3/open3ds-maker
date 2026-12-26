# Einmaliger Umbau, wird vom ersten GitHub-Lauf ausgeführt und danach gelöscht.
import pathlib, shutil
from PIL import Image

def sub(f, old, new, n=1):
    p=pathlib.Path(f); s=p.read_text(); assert old in s, (f,old); p.write_text(s.replace(old,new) if n==0 else s.replace(old,new,n))
def between(f, a, b, new):
    p=pathlib.Path(f); s=p.read_text(); i=s.index(a); j=s.index(b); p.write_text(s[:i]+new+s[j:])

syscalls="ControlMemory QueryMemory ExitProcess GetProcessAffinityMask SetProcessAffinityMask GetProcessIdealProcessor SetProcessIdealProcessor CreateThread ExitThread SleepThread GetThreadPriority SetThreadPriority GetThreadAffinityMask SetThreadAffinityMask GetThreadIdealProcessor SetThreadIdealProcessor GetCurrentProcessorNumber Run CreateMutex ReleaseMutex CreateSemaphore ReleaseSemaphore CreateEvent SignalEvent ClearEvent CreateTimer SetTimer CancelTimer ClearTimer CreateMemoryBlock MapMemoryBlock UnmapMemoryBlock CreateAddressArbiter ArbitrateAddress CloseHandle WaitSynchronization1 WaitSynchronizationN SignalAndWait DuplicateHandle GetSystemTick GetHandleInfo GetSystemInfo GetProcessInfo GetThreadInfo ConnectToPort SendSyncRequest1 SendSyncRequest2 SendSyncRequest3 SendSyncRequest4 SendSyncRequest OpenProcess OpenThread GetProcessId GetProcessIdOfThread GetThreadId GetResourceLimit GetResourceLimitLimitValues GetResourceLimitCurrentValues GetThreadContext Break OutputDebugString".split()
deps=dict(ac=24,cfg=17,codec=18,csnd=27,dsp="1a",gpio="1b",gsp="1c",hid="1d",i2c="1e",ir=33,mcu="1f",pdn=21,ptm=22)
r='''BasicInfo:
  Title: "$(TITLE)"
  ProductCode: "CTR-P-O3DS"
  Logo: Nintendo
RomFs:
  RootPath: "$(ROMFS)"
TitleInfo:
  Category: Application
  UniqueId: $(UID)
Option:
  UseOnSD: true
  FreeProductCode: true
  MediaFootPadding: false
  EnableCrypt: false
  EnableCompress: true
AccessControlInfo:
  CoreVersion: 2
  DescVersion: 2
  ReleaseKernelMajor: "02"
  ReleaseKernelMinor: "33"
  UseExtSaveData: false
  FileSystemAccess:
    - DirectSdmc
  MemoryType: Application
  SystemMode: 64MB
  SystemModeExt: Legacy
  CpuSpeed: 268MHz
  EnableL2Cache: false
  IdealProcessor: 0
  AffinityMask: 1
  Priority: 16
  MaxCpu: 0
  HandleTableSize: 0x200
  IORegisterMapping:
    - 1ff00000-1ff7ffff
  MemoryMapping:
    - 1f000000-1f5fffff:r
  SystemCallAccess:
'''+"".join(f"    {n}: {i}\n" for i,n in enumerate(syscalls,1))+"  ServiceAccessControl:\n"+"".join(f"    - {s}\n" for s in "APT:U ac:u cfg:u csnd:SND dsp::DSP fs:USER gsp::Gpu gsp::Lcd hid:USER ir:rst ndm:u ptm:u ptm:sysm".split())+'''SystemControlInfo:
  SaveDataSize: 0K
  RemasterVersion: 0
  StackSize: 0x40000
  Dependency:
'''+"".join(f"    {k}: 0x00040130000{ '0' }{int(str(v),16):02x}02\n" for k,v in deps.items())
pathlib.Path('runtime/app.rsf').write_text(r)

m='runtime/source/main.cpp'
for o,n in [('C3D_init(','C3D_Init('),('C2D_init(','C2D_Init('),('C2D_fini','C2D_Fini'),('C3D_fini','C3D_Fini'),('keysDown','kDown'),('keysHeld','kHeld'),('hidCirclePadRead','hidCircleRead'),('"data/','"romfs:/')]: sub(m,o,n,0)
sub(m,'audio::init();','romfsInit();\n    audio::init();')
sub(m,'    gfxExit();','    romfsExit();\n    gfxExit();')
between(m,'        // Start or Select exits','        u32 kHeld','        // Start pausiert, Start + Select beendet.\n        u32 both = KEY_START | KEY_SELECT;\n        if ((hidKeysHeld() & both) == both) break;\n        if (kDown & KEY_START) game.togglePause();\n\n')
sub('runtime/source/game.h','bool isPaused()','void togglePause() { paused = !paused; }\n    bool isPaused()')
sub('runtime/source/game.cpp','C3D_RenderTargetFree','C3D_RenderTargetDelete',0)
sub('runtime/source/game.cpp','"data/sfx_"','"romfs:/sfx_"')
b='src-tauri/src/builder.rs'
sub(b,'&["3dsxtool", "makerom", "bannertool", "mkromfs3ds", "smdhtool"]','&["3dsxtool", "makerom", "bannertool", "runtime.elf", "app.rsf"]')
between(b,'fn find_in_dirs(tool','/// Validate that a project','''/// Findet die mitgelieferten Werkzeuge (Ordner aus O3M_TOOLCHAIN).
pub fn detect_toolchain() -> ToolchainInfo {
    let dir = std::env::var_os("O3M_TOOLCHAIN")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("toolchain"));
    let (mut tools, mut missing) = (Vec::new(), Vec::new());
    for tool in REQUIRED_TOOLS {
        let found = [dir.join(tool), dir.join(format!("{tool}.exe"))].into_iter().find(|p| p.is_file());
        match found {
            Some(p) => tools.push((tool.to_string(), p.to_string_lossy().to_string())),
            None => missing.push(tool.to_string()),
        }
    }
    let found = dir.is_dir().then(|| dir.to_string_lossy().to_string());
    ToolchainInfo { devkitpro: found.clone(), devkitarm: found, tools, missing }
}

''')
pr='src-tauri/src/project.rs'
between(pr,'/// Generate a unique 16-hex-char','#[cfg(test)]','''/// Titel-ID mit Unique ID im Homebrew-Bereich 0xF0000-0xF7FFF.
pub fn generate_title_id() -> String {
    let micros = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_micros())
        .unwrap_or(0);
    format!("00040000{:06X}00", 0xF0000 | (micros & 0x7FFF) as u32)
}

''')
sub(pr,'id.starts_with("0004000000")','id.starts_with("000400000F")')
l='src-tauri/src/lib.rs'
sub(l,'tauri::Builder::default()\n','tauri::Builder::default()\n        .setup(|app| {\n            use tauri::Manager;\n            std::env::set_var("O3M_TOOLCHAIN", app.path().resource_dir()?.join("toolchain"));\n            Ok(())\n        })\n')
sub(l,'    project.save_atomic(&path)?;\n    Ok(path','''    project.save_atomic(&path)?;
    // Standard-Icon und -Banner mitgeben, damit sofort gebaut werden kann.
    if let Some(tools) = std::env::var_os("O3M_TOOLCHAIN") {
        let assets = Path::new(&dir).join("assets");
        std::fs::create_dir_all(&assets).map_err(|e| e.to_string())?;
        for file in ["icon.png", "banner.png"] {
            let to = assets.join(file);
            if !to.exists() {
                std::fs::copy(Path::new(&tools).join(file), to).map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(path''')
sub('src-tauri/tauri.conf.json','"active": true,','"active": true,\n    "resources": { "../toolchain/": "toolchain/" },\n    "macOS": { "signingIdentity": "-" },')
a='src/App.tsx'
sub(a,'const [runtimeDir, setRuntimeDir] = useState("");','const runtimeDir = "bundled";')
between(a,'<label>\n                    Runtime-Ordner','<label>\n                    Ausgabeformat','')
sub(a,'kompiliert und paketiert lokal','paketiert lokal')
sub('examples/minimal-project/project.o3dsproj','0004000000abcdef','000400000F3D5000',0)
bp='examples/minimal-project/assets/banner.png'
Image.open(bp).convert('RGBA').resize((256,128)).save(bp)
shutil.rmtree('runtime/demo3d')
sub('.gitignore','\n','\ntoolchain/*\n!toolchain/.gitkeep\n')
pathlib.Path('toolchain').mkdir(exist_ok=True)
pathlib.Path('toolchain/.gitkeep').touch()
