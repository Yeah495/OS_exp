import subprocess
from pathlib import Path

base_address = 0x80400000
step = 0x20000
linker = Path("src/linker.ld")

original = linker.read_text()

apps = sorted(
    p.stem for p in Path("src/bin").glob("*.rs")
)

try:
    for app_id, app in enumerate(apps):
        address = base_address + step * app_id

        modified = original.replace(
            hex(base_address),
            hex(address)
        )

        linker.write_text(modified)

        print(
            "[build.py] application {} start with address {}".format(
                app, hex(address)
            )
        )

        subprocess.run(
            ["cargo", "build", "--bin", app, "--release"],
            check=True
        )

finally:
    linker.write_text(original)