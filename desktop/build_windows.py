"""Build the Windows x64 release executable with its icon. Requires the Windows SDK."""
import os
from pathlib import Path
import shutil
import subprocess

HERE = Path(__file__).resolve().parent


def find_rc():
    compiler = shutil.which("rc.exe")
    if compiler:
        return compiler
    sdk = Path(os.environ["ProgramFiles(x86)"]) / "Windows Kits/10/bin"
    candidates = list(sdk.glob("10.*/x64/rc.exe"))
    if not candidates:
        raise SystemExit("Windows SDK resource compiler (rc.exe) is required.")
    return max(candidates, key=lambda p: tuple(map(int, p.parents[1].name.split("."))))


if __name__ == "__main__":
    target = HERE / "target"
    target.mkdir(exist_ok=True)
    resource = target / "sampler-icon.res"
    subprocess.run([find_rc(), "/nologo", "/fo", resource, "app.rc"],
                   cwd=HERE / "assets", check=True)
    env = os.environ.copy()
    # Apply to dependencies too: panic locations can embed the Cargo registry path.
    flags = [f"--remap-path-prefix={Path.home()}=/build/home",
             f"--remap-path-prefix={HERE.parent}=/src"]
    env["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(flags)
    subprocess.run(["cargo", "+stable", "rustc", "--locked", "--release",
                    "--target", "x86_64-pc-windows-msvc", "--bin", "esp32c6-sampler",
                    "--", "-C", f"link-arg={resource}", "-C", "link-arg=/PDBALTPATH:sampler.pdb"],
                   cwd=HERE, env=env, check=True)
