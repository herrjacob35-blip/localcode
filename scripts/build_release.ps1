cargo build --release --locked
if ($LASTEXITCODE -ne 0) {
    exit $LASTEXITCODE
}
New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item target/release/localcode.exe dist/localcode-x86_64-pc-windows-msvc.exe
$hash = Get-FileHash dist/localcode-x86_64-pc-windows-msvc.exe -Algorithm SHA256
"$($hash.Hash.ToLower())  localcode-x86_64-pc-windows-msvc.exe" |
    Set-Content dist/localcode-x86_64-pc-windows-msvc.exe.sha256