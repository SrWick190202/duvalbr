# DUVALBR signatures

SrWick190202 signs the exact bytes of the portable ZIP and the SHA256SUMS.txt file with a dedicated Ed25519 key. Keep the matching .sig file beside each download. The signature is separate from Windows Authenticode.

Obtain [the public key](../scripts/duvalbr.allowed_signers) from a trusted copy of the [SrWick190202 repository](https://github.com/SrWick190202/duvalbr). Confirm the fingerprint through a trusted channel before relying on it.

```text
SHA256:AlKmAfYDdGMysRlIpQ1aVpGqkXU/FPUID6clV1KoA9g
```

From a trusted source checkout in PowerShell, with OpenSSH available, verify a download without running it.

```powershell
./scripts/sign-release.ps1 -VerifyOnly -File ./duvalbr-win64.zip
./scripts/sign-release.ps1 -VerifyOnly -File ./SHA256SUMS.txt
```

In Git Bash, the equivalent for the ZIP is

```bash
ssh-keygen -Y verify -f scripts/duvalbr.allowed_signers -I SrWick190202 -n duvalbr -s duvalbr-win64.zip.sig < duvalbr-win64.zip
```

If verification fails, do not use that file. A successful check means that the holder of the corresponding key signed the file and its contents are unchanged. Read [ATTRIBUTION.md](../ATTRIBUTION.md) for reuse terms.
