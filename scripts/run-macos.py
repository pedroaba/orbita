#!/usr/bin/env python3
"""Give cargo run a stable macOS signing identity before executing the binary."""
import os
from pathlib import Path
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parent.parent
LOCAL_IDENTITY = ROOT / ".cargo" / "macos-signing-identity"
IDENTIFIER = "com.pedroaba.orbita.dev"


def signing_identity():
    requested = os.environ.get("ORBITA_CODESIGN_IDENTITY", "").strip()
    if not requested and LOCAL_IDENTITY.is_file():
        requested = LOCAL_IDENTITY.read_text().strip()
    if not requested:
        return None
    result = subprocess.run(
        ["/usr/bin/security", "find-identity", "-v", "-p", "codesigning"],
        capture_output=True, text=True, check=True,
    )
    identities = re.findall(r'^\s*\d+\)\s+([A-Fa-f0-9]{40})\s+"([^"]+)"', result.stdout, re.MULTILINE)
    matches = [fingerprint.upper() for fingerprint, name in identities
               if requested.upper() == fingerprint.upper() or requested == name]
    if len(matches) != 1:
        raise RuntimeError("A identidade configurada deve corresponder a exatamente um certificado válido de assinatura no Chaves.")
    return matches[0]


def main():
    if sys.platform != "darwin":
        raise RuntimeError("Este runner é exclusivo do macOS.")
    arguments = sys.argv[1:]
    identity = signing_identity()
    if arguments == ["--check"]:
        if not identity:
            raise RuntimeError("Configure ORBITA_CODESIGN_IDENTITY ou .cargo/macos-signing-identity.")
        print(f"Identidade de desenvolvimento disponível: {identity}")
        return
    sign_only = bool(arguments and arguments[0] == "--sign-only")
    if sign_only:
        arguments.pop(0)
    if not arguments:
        raise RuntimeError("Informe o executável que será assinado e iniciado.")
    binary = Path(arguments[0]).resolve(strict=True)
    if identity and os.environ.get("ORBITA_ALLOW_ADHOC") != "1":
        requirement = f'identifier "{IDENTIFIER}" and certificate leaf = H"{identity}"'
        # Changing the executable's bytes on every launch is unnecessary. Re-sign
        # only when a new cargo build no longer satisfies the stable requirement.
        valid = subprocess.run(
            ["/usr/bin/codesign", "--verify", "--strict", "-R", "=" + requirement, str(binary)],
            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL,
        )
        if valid.returncode:
            subprocess.run([
                "/usr/bin/codesign", "--force", "--timestamp=none", "--sign", identity,
                "--identifier", IDENTIFIER, "--requirements", f"=designated => {requirement}", str(binary),
            ], check=True)
        subprocess.run([
            "/usr/bin/codesign", "--verify", "--strict", "-R", "=" + requirement, str(binary),
        ], check=True)
    elif not identity:
        print("Órbita: sem identidade estável configurada. O Keychain pode pedir autorização novamente após recompilar. Veja README.md.", file=sys.stderr)
    if not sign_only:
        os.execv(str(binary), [str(binary), *arguments[1:]])


if __name__ == "__main__":
    try:
        main()
    except (OSError, RuntimeError, subprocess.CalledProcessError) as error:
        print(f"Não foi possível preparar o Órbita: {error}", file=sys.stderr)
        sys.exit(1)
