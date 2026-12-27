$ErrorActionPreference='SilentlyContinue'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
function Query($class){ @(Get-CimInstance -ClassName $class -ErrorAction SilentlyContinue) }
function GB($n){ if($null -ne $n -and $n -gt 0){ '{0:N2} GB' -f ($n/1GB) } else {$null} }
$os=Query Win32_OperatingSystem | Select-Object -First 1
$board=Query Win32_BaseBoard | Select-Object -First 1
$bios=Query Win32_BIOS | Select-Object -First 1
$computer=Query Win32_ComputerSystem | Select-Object -First 1
$ram=@(Query Win32_PhysicalMemory)
$slots=@(Query Win32_PhysicalMemoryArray)
$cpu=@(Query Win32_Processor | ForEach-Object { @{
 'Model'=$_.Name; 'Cores'=$_.NumberOfCores; 'Threads'=$_.NumberOfLogicalProcessors;
 'Maximum clock (MHz)'=$_.MaxClockSpeed; 'L2 cache (KB)'=$_.L2CacheSize; 'L3 cache (KB)'=$_.L3CacheSize
} })
$gpu=@(Query Win32_VideoController | ForEach-Object {
 # AdapterRAM is a 32-bit field and is unreliable for modern GPUs.
 $vram=$null
 $id=$_.PNPDeviceID
 if($id){$dev=Get-ItemProperty -LiteralPath ("HKLM:\SYSTEM\CurrentControlSet\Enum\"+$id);if($dev.Driver){$driver=Get-ItemProperty -LiteralPath ("HKLM:\SYSTEM\CurrentControlSet\Control\Class\"+$dev.Driver);$vram=$driver.'HardwareInformation.qwMemorySize'}}
 @{
 'Model'=$_.Name; 'VRAM'=(GB $vram); 'Driver'=$_.DriverVersion;
 'Resolution'=if($_.CurrentHorizontalResolution -and $_.CurrentVerticalResolution){"$($_.CurrentHorizontalResolution) x $($_.CurrentVerticalResolution)"}else{$null};
 'Refresh (Hz)'=if($_.CurrentRefreshRate -gt 0){$_.CurrentRefreshRate}else{$null}
 } })
$memory=@(@{'Installed'=(GB $computer.TotalPhysicalMemory);'Reported slots'=if($slots.Count){($slots|Measure-Object MemoryDevices -Sum).Sum}else{$null};'Populated slots'=if($ram.Count){$ram.Count}else{$null}})
$memory+=@($ram|ForEach-Object {@{'Slot'=$_.DeviceLocator;'Capacity'=(GB $_.Capacity);'Configured speed (MT/s)'=$_.ConfiguredClockSpeed;'Manufacturer'=$_.Manufacturer;'Part number'=$_.PartNumber}})
$disks=@(Query Win32_DiskDrive | ForEach-Object {@{'Model'=$_.Model;'Capacity'=(GB $_.Size);'Interface (WMI)'=$_.InterfaceType}})
$volumes=@(Get-CimInstance Win32_LogicalDisk -Filter 'DriveType=3' | ForEach-Object {@{'Volume'=$_.DeviceID;'Label'=$_.VolumeName;'Capacity'=(GB $_.Size);'Free'=(GB $_.FreeSpace)}})
$network=@(Get-CimInstance Win32_NetworkAdapterConfiguration -Filter 'IPEnabled=True'|ForEach-Object {
 $adapter=Get-CimInstance Win32_NetworkAdapter -Filter ("Index="+$_.Index)
 @{'Adapter'=$_.Description;'IP'=($_.IPAddress -join ', ');'MAC'=$_.MACAddress;'Link (Mbps)'=if($adapter.Speed){[math]::Round($adapter.Speed/1000000)}else{$null}}
})
$activation=Get-CimInstance SoftwareLicensingProduct -Filter "ApplicationID='55c92734-d682-4d71-983e-d6ec3f16059f' AND PartialProductKey IS NOT NULL" | Select-Object -First 1
$license=if($activation){switch($activation.LicenseStatus){0{'Unlicensed'} 1{'Licensed'} 2{'Grace period'} 3{'Grace period'} 4{'Non-genuine grace'} 5{'Notification'} 6{'Extended grace'} default{$null}}}
$tpm=Get-Tpm
$secure=$null;try{$secure=Confirm-SecureBootUEFI -ErrorAction Stop}catch{}
$firmware=(Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control').PEFirmwareType
$defender=Get-MpComputerStatus
@{
 'CPU'=$cpu
 'GPU / Display'=$gpu
 'RAM'=$memory
 'Motherboard / BIOS'=@(@{'Manufacturer'=$board.Manufacturer;'Model'=$board.Product;'BIOS vendor'=$bios.Manufacturer;'BIOS version'=$bios.SMBIOSBIOSVersion;'Chipset'=$null})
 'Storage devices'=$disks
 'Storage volumes'=$volumes
 'Windows'=@(@{'Edition'=$os.Caption;'Version'=$os.Version;'Build'=$os.BuildNumber;'Architecture'=$os.OSArchitecture;'Activation'=$license})
 'Network'=$network
 'Security'=@(@{'TPM present'=$tpm.TpmPresent;'TPM ready'=$tpm.TpmReady;'Secure Boot'=$secure;'Firmware'=switch($firmware){1{'BIOS'} 2{'UEFI'} default{$null}};'Antivirus enabled'=$defender.AntivirusEnabled;'Real-time protection'=$defender.RealTimeProtectionEnabled})
} | ConvertTo-Json -Depth 8 -Compress
