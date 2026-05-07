$path = Join-Path $PSScriptRoot "src-tauri\Cargo.toml"

$lines = @(
  '[package]'
  'name = "picaflor_tauri"'
  'version = "0.1.0"'
  'description = "Picaflor desktop built with Tauri"'
  'authors = ["CoipoNorte"]'
  'edition = "2021"'
  ''
  '[lib]'
  'name = "picaflor_tauri_lib"'
  'crate-type = ["staticlib", "cdylib", "rlib"]'
  ''
  '[build-dependencies]'
  'tauri-build = { version = "2", features = [] }'
  ''
  '[dependencies]'
  'tauri = { version = "2", features = [] }'
  'tauri-plugin-dialog = "2"'
  'serde = { version = "1", features = ["derive"] }'
  'serde_json = "1"'
  'ignore = "0.4"'
  'toml = "0.8"'
  'regex = "1"'
)

$content = [string]::Join("`n", $lines) + "`n"
$encoding = [System.Text.UTF8Encoding]::new($false)
[System.IO.File]::WriteAllText($path, $content, $encoding)
Write-Host "Cargo.toml corregido."