#!/usr/bin/env python3
"""Install the signed Órbita bundle without changing its macOS identity."""
import argparse
from pathlib import Path
import re
import shutil
import subprocess
import tempfile


BUNDLE_IDENTIFIER = "com.pedroaba.orbita"
REPOSITORY = Path(__file__).resolve().parent.parent


def run(*args):
    result = subprocess.run(args, capture_output=True, text=True, check=True)
    return result.stdout + result.stderr


def verify(app):
    info = app / "Contents/Info.plist"
    identifier = run(
        "/usr/libexec/PlistBuddy", "-c", "Print :CFBundleIdentifier", str(info)
    ).strip()
    if identifier != BUNDLE_IDENTIFIER:
        raise RuntimeError(f"Identificador inesperado em {app}.")
    run("/usr/bin/codesign", "--verify", "--strict", str(app))
    signature = run("/usr/bin/codesign", "-d", "-r-", str(app))
    match = re.search(r"^#?\s*designated => (.+)$", signature, re.MULTILINE)
    if not match or "cdhash" in match[1]:
        raise RuntimeError("A instalação requer o pacote com assinatura estável.")
    return match[1]


def check_not_running(app):
    executable = str(app / "Contents/MacOS/orbita")
    processes = run("/bin/ps", "-axo", "comm=").splitlines()
    if any(process.strip() == executable for process in processes):
        raise RuntimeError("Use Sair do Órbita antes de atualizar o aplicativo instalado.")


def install(source, destination):
    identity = verify(source)
    if destination.is_symlink():
        raise RuntimeError("O destino do Órbita não pode ser um link simbólico.")
    check_not_running(destination)
    if destination.exists() and verify(destination) != identity:
        raise RuntimeError("A assinatura difere da instalação atual. Use o mesmo certificado.")

    stage = Path(tempfile.mkdtemp(prefix=".orbita-install-", dir=destination.parent))
    incoming = stage / "Orbita.app"
    previous = stage / "previous.app"
    incoming_moved = False
    try:
        run("/usr/bin/ditto", str(source), str(incoming))
        if verify(incoming) != identity:
            raise RuntimeError("A cópia de instalação tem uma identidade diferente.")
        check_not_running(destination)
        if destination.is_symlink():
            raise RuntimeError("O destino foi alterado durante a cópia.")
        if destination.exists():
            if verify(destination) != identity:
                raise RuntimeError("A instalação foi alterada durante a cópia.")
            destination.rename(previous)
        incoming.rename(destination)
        incoming_moved = True
        if verify(destination) != identity:
            raise RuntimeError("A assinatura da instalação não passou na verificação.")
    except BaseException:
        try:
            if incoming_moved:
                destination.rename(incoming)
            if previous.exists():
                previous.rename(destination)
        except OSError as recovery_error:
            raise RuntimeError(f"Falha ao restaurar a instalação. Cópias preservadas em {stage}.") from recovery_error
        shutil.rmtree(stage)
        raise
    else:
        shutil.rmtree(stage)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, default=REPOSITORY / "target/macos/Orbita.app")
    parser.add_argument("--destination", type=Path, default=Path("/Applications/Orbita.app"))
    arguments = parser.parse_args()
    try:
        install(arguments.source.absolute(), arguments.destination.absolute())
    except (OSError, RuntimeError, subprocess.CalledProcessError) as error:
        parser.exit(1, f"Instalação interrompida. {error}\n")
    print(f"Órbita instalado em {arguments.destination}")


if __name__ == "__main__":
    main()
