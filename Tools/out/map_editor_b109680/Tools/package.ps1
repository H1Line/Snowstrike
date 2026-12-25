$ErrorActionPreference='Stop'
Push-Location (Split-Path $PSScriptRoot)
try {
    $readme=(Get-Content README.md -Raw -Encoding UTF8).Split('## Исходники и сборка')[0]
    $readme=$readme.Replace('[Snowstrike98.exe](Build/Windows/Snowstrike98.exe)','Snowstrike98.exe').Replace('[Build/Server](Build/Server)','втором архиве Snowstrike98-Server.zip').Replace('.\Build\Server\SnowstrikeServer.console.exe','.\SnowstrikeServer.console.exe')
    foreach($name in 'Windows','Server'){
        $zip="Build/Snowstrike98-$name.zip"
        Set-Content "Build/$name/README.md" $readme -Encoding UTF8
        Copy-Item GAME_DESIGN.md,KNOWN_ISSUES.md -Destination "Build/$name/"
        Compress-Archive -Path "Build/$name/*" -DestinationPath $zip -Force -CompressionLevel Optimal
        $data=[IO.Compression.ZipFile]::OpenRead((Resolve-Path $zip).Path)
        try {
            foreach($entry in $data.Entries){
                $stream=$entry.Open()
                try {
                    $digest=(Get-FileHash -InputStream $stream -Algorithm SHA256).Hash
                    $orig=(Get-FileHash -LiteralPath ("Build/$name/"+$entry.Name) -Algorithm SHA256).Hash
                    if($digest -ne $orig){throw "Invalid entry $entry"}
                } finally { $stream.Dispose() }
            }
        } finally { $data.Dispose() }
        Get-FileHash $zip -Algorithm SHA256
    }
} finally { Pop-Location }