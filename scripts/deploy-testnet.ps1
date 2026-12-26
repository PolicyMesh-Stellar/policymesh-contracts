param(
    [Parameter(Mandatory = $false)]
    [string]$Identity = "policymesh-admin",

    [Parameter(Mandatory = $false)]
    [string]$Network = "testnet"
)

$ErrorActionPreference = "Stop"

Write-Host "=== 1. Building PolicyMesh Soroban WASM artifacts ===" -ForegroundColor Cyan
stellar contract build
if ($LASTEXITCODE -ne 0) { throw "stellar contract build failed" }

$wasmDir = Join-Path $PSScriptRoot "..\target\wasm32v1-none\release"
$registryWasm = Join-Path $wasmDir "policy_registry.wasm"
$duressWasm   = Join-Path $wasmDir "duress_policy.wasm"
$spendCapWasm = Join-Path $wasmDir "agent_spend_cap.wasm"

Write-Host "=== 2. Deploying policy-registry to $Network ===" -ForegroundColor Cyan
$registryId = (stellar contract deploy --wasm $registryWasm --source $Identity --network $Network).Trim()
Write-Host "policy-registry ID: $registryId" -ForegroundColor Green

Write-Host "=== 3. Deploying duress-policy to $Network ===" -ForegroundColor Cyan
$duressId = (stellar contract deploy --wasm $duressWasm --source $Identity --network $Network).Trim()
$duressHash = (stellar contract upload --wasm $duressWasm --source $Identity --network $Network).Trim()
Write-Host "duress-policy ID: $duressId (WASM: $duressHash)" -ForegroundColor Green

Write-Host "=== 4. Deploying agent-spend-cap to $Network ===" -ForegroundColor Cyan
$spendCapId = (stellar contract deploy --wasm $spendCapWasm --source $Identity --network $Network).Trim()
$spendCapHash = (stellar contract upload --wasm $spendCapWasm --source $Identity --network $Network).Trim()
Write-Host "agent-spend-cap ID: $spendCapId (WASM: $spendCapHash)" -ForegroundColor Green

Write-Host "=== 5. Initializing policy-registry and registering policies ===" -ForegroundColor Cyan
$adminAddr = (stellar keys address $Identity).Trim()
stellar contract invoke --id $registryId --source $Identity --network $Network -- initialize --admin $adminAddr
stellar contract invoke --id $registryId --source $Identity --network $Network -- register_policy --name duress_policy --wasm_hash $duressHash --version 1
stellar contract invoke --id $registryId --source $Identity --network $Network -- register_policy --name agent_spend_cap --wasm_hash $spendCapHash --version 1

Write-Host "`n=== Deployment Complete ===" -ForegroundColor Green
Write-Host "NEXT_PUBLIC_REGISTRY_CONTRACT_ID=$registryId"
Write-Host "NEXT_PUBLIC_DURESS_CONTRACT_ID=$duressId"
Write-Host "NEXT_PUBLIC_SPEND_CAP_CONTRACT_ID=$spendCapId"
