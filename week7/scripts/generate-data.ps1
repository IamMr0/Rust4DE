param(
    [ValidateRange(1, 10000000)]
    [int]$Rows = 10000
)
$ErrorActionPreference = 'Stop'
$weekDirectory = Split-Path -Parent $PSScriptRoot
$destination = Join-Path $weekDirectory 'generated'
New-Item -ItemType Directory -Path $destination -Force | Out-Null
$path = Join-Path $destination "transactions-$Rows.csv"
$writer = [System.IO.StreamWriter]::new($path, $false, [System.Text.UTF8Encoding]::new($false))
try {
    $writer.WriteLine('transaction_id,customer,amount_cents')
    for ($index = 1; $index -le $Rows; $index++) {
        $customer = $index % 100
        $cents = ($index % 1000) * 100
        $writer.WriteLine("tx$index,customer$customer,$cents")
    }
} finally {
    $writer.Dispose()
}
Write-Output "Generated $Rows deterministic records at $path"
