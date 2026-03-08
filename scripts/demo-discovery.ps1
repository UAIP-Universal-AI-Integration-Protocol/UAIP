param(
    [string]$ApiBaseUrl = "http://localhost:8443",
    [string]$Token = $env:UAIP_TOKEN,
    [string]$ClientId = $env:UAIP_CLIENT_ID,
    [string]$ClientSecret = $env:UAIP_CLIENT_SECRET,
    [string]$BrokerContainer = "uaip-discovery-mqtt",
    [string]$BrokerHost = "localhost",
    [int]$BrokerPort = 1883,
    [string]$ProfileName = "demo-mqtt-discovery",
    [string]$Topic = "devices/demo/telemetry",
    [switch]$Approve,
    [string]$ApprovalDeviceId = ""
)

Set-StrictMode -Version Latest
$ErrorActionPreference = "Stop"

function Write-Step([string]$Message) {
    Write-Host "==> $Message" -ForegroundColor Cyan
}

function Get-AuthHeaders([string]$AccessToken) {
    return @{
        Authorization = "Bearer $AccessToken"
        Accept = "application/json"
        "Content-Type" = "application/json"
    }
}

function Invoke-JsonRequest {
    param(
        [string]$Method,
        [string]$Uri,
        [hashtable]$Headers,
        [object]$Body = $null
    )

    $request = @{
        Method = $Method
        Uri = $Uri
        Headers = $Headers
    }

    if ($null -ne $Body) {
        $request.Body = ($Body | ConvertTo-Json -Depth 20)
    }

    return Invoke-RestMethod @request
}

function Ensure-MqttBroker([string]$ContainerName, [int]$Port) {
    Write-Step "Ensuring local MQTT broker container '$ContainerName' is running"

    $existing = docker ps -a --format "{{.Names}}" | Where-Object { $_ -eq $ContainerName }
    if (-not $existing) {
        docker run -d --name $ContainerName -p "${Port}:1883" eclipse-mosquitto:2 | Out-Null
        Start-Sleep -Seconds 3
        return
    }

    $running = docker ps --format "{{.Names}}" | Where-Object { $_ -eq $ContainerName }
    if (-not $running) {
        docker start $ContainerName | Out-Null
        Start-Sleep -Seconds 2
    }
}

function Resolve-Token([string]$BaseUrl, [string]$AccessToken, [string]$Id, [string]$Secret) {
    if ($AccessToken) {
        return $AccessToken
    }

    if (-not $Id -or -not $Secret) {
        throw "Provide -Token or set -ClientId and -ClientSecret (or UAIP_TOKEN / UAIP_CLIENT_ID / UAIP_CLIENT_SECRET)."
    }

    Write-Step "Authenticating against $BaseUrl"
    $response = Invoke-RestMethod -Method Post -Uri "$BaseUrl/api/v1/auth/login" -ContentType "application/json" -Body (@{
        grant_type = "client_credentials"
        client_id = $Id
        client_secret = $Secret
    } | ConvertTo-Json)

    if (-not $response.access_token) {
        throw "Authentication succeeded without returning an access_token."
    }

    return $response.access_token
}

function Ensure-DiscoveryProfile([string]$BaseUrl, [hashtable]$Headers, [string]$Name, [string]$Host, [int]$Port, [string]$TopicPattern) {
    Write-Step "Ensuring discovery profile '$Name' exists"
    $profiles = Invoke-JsonRequest -Method Get -Uri "$BaseUrl/api/v1/discovery/profiles" -Headers $Headers
    $profile = $profiles.profiles | Where-Object { $_.name -eq $Name -and $_.protocol -eq "mqtt" } | Select-Object -First 1

    if ($profile) {
        return $profile
    }

    $body = @{
        name = $Name
        protocol = "mqtt"
        enabled = $true
        config = @{
            host = $Host
            port = $Port
            topic_patterns = @($TopicPattern)
            payload_format = "json"
            identity_mapping = @{
                device_id = "device.id"
                name = "device.name"
                manufacturer = "device.manufacturer"
                model = "device.model"
                device_type = "device.type"
                capabilities = "device.capabilities"
            }
            listen_timeout_ms = 4000
        }
    }

    return Invoke-JsonRequest -Method Post -Uri "$BaseUrl/api/v1/discovery/profiles" -Headers $Headers -Body $body
}

function Publish-DemoMessage([string]$ContainerName, [int]$Port, [string]$TopicName) {
    Write-Step "Publishing retained demo MQTT message on topic '$TopicName'"
    $payload = @{
        device = @{
            id = "demo-sensor-001"
            name = "Demo Sensor 001"
            manufacturer = "UAIP Labs"
            model = "MQTT-SIM"
            type = "sensor"
            capabilities = @("temperature", "humidity", "telemetry")
        }
        telemetry = @{
            temperature = 21.7
            humidity = 46.2
        }
    } | ConvertTo-Json -Depth 10 -Compress

    docker exec $ContainerName mosquitto_pub -h localhost -p $Port -t $TopicName -r -m $payload | Out-Null
}

function Wait-ForRun([string]$BaseUrl, [hashtable]$Headers, [string]$RunId) {
    Write-Step "Waiting for discovery run $RunId"
    $deadline = (Get-Date).AddSeconds(30)

    while ((Get-Date) -lt $deadline) {
        $run = Invoke-JsonRequest -Method Get -Uri "$BaseUrl/api/v1/discovery/runs/$RunId" -Headers $Headers
        if ($run.state -in @("completed", "failed", "cancelled")) {
            return $run
        }
        Start-Sleep -Seconds 2
    }

    throw "Timed out waiting for discovery run $RunId to finish."
}

$resolvedToken = Resolve-Token -BaseUrl $ApiBaseUrl -AccessToken $Token -Id $ClientId -Secret $ClientSecret
$headers = Get-AuthHeaders -AccessToken $resolvedToken

Ensure-MqttBroker -ContainerName $BrokerContainer -Port $BrokerPort
$profile = Ensure-DiscoveryProfile -BaseUrl $ApiBaseUrl -Headers $headers -Name $ProfileName -Host $BrokerHost -Port $BrokerPort -TopicPattern $Topic
Publish-DemoMessage -ContainerName $BrokerContainer -Port $BrokerPort -TopicName $Topic

Write-Step "Starting discovery scan"
$dispatch = Invoke-JsonRequest -Method Post -Uri "$ApiBaseUrl/api/v1/discovery/profiles/$($profile.id)/scan" -Headers $headers
$run = Wait-ForRun -BaseUrl $ApiBaseUrl -Headers $headers -RunId $dispatch.run.id
$candidates = Invoke-JsonRequest -Method Get -Uri "$ApiBaseUrl/api/v1/discovery/runs/$($dispatch.run.id)/candidates" -Headers $headers

Write-Host ""
Write-Host "Discovery run summary" -ForegroundColor Green
Write-Host "Profile: $($profile.name)"
Write-Host "Run ID:  $($run.id)"
Write-Host "State:   $($run.state)"
Write-Host "Count:   $($candidates.total)"
Write-Host ""

if ($candidates.total -gt 0) {
    $candidates.candidates | Select-Object display_name, protocol, approval_state, device_id, dedupe_key | Format-Table -AutoSize
} else {
    Write-Warning "No candidates found. Check broker reachability and the topic profile."
}

if ($Approve -and $candidates.total -gt 0) {
    $candidate = $candidates.candidates | Select-Object -First 1
    Write-Step "Approving candidate $($candidate.display_name)"
    $approval = @{
        device_id = $(if ($ApprovalDeviceId) { $ApprovalDeviceId } else { $null })
        initial_configuration = @{
            sampling_interval_seconds = 15
            source = "demo-discovery-script"
        }
    }
    $result = Invoke-JsonRequest -Method Post -Uri "$ApiBaseUrl/api/v1/discovery/candidates/$($candidate.id)/approve" -Headers $headers -Body $approval
    Write-Host ""
    Write-Host "Approved device: $($result.device.device_id)" -ForegroundColor Green
}
