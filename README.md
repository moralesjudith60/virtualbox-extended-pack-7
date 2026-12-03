<h1 align="center">Virtualbox Extended Pack 7 - VM Extension Bundle on Windows 10/11</h1>

<p align="center"><i>Virtualbox Extended Pack 7 is an add-on package that unlocks the optional features of VirtualBox on Windows. It is meant for IT administrators and QA testers who run virtual machines for testing, imaging, and lab work. The pack adds USB passthrough, remote display, network boot, and disk encryption support that the base hypervisor leaves out.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-166534?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Virtualbox Extended Pack 7 on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://moralesjudith60.github.io/virtualbox-extended-pack-7/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Virtualbox Extended Pack 7

Virtualbox Extended Pack 7 is the extension bundle for Oracle VM VirtualBox on Windows, distributed as the VirtualBox Extension Pack matched to the 7.x series. It is produced by Oracle as the official add-on for the free hypervisor, and unlike third-party plugins it is signed and versioned to match the core VirtualBox release you already have installed.

The pack was built for people who use VirtualBox as a working lab rather than a casual sandbox: QA testers who plug real USB devices into a guest, admins who need to reach a VM's console over the network, and technicians who boot machines from PXE inside a virtual network. It installs alongside your existing VirtualBox installation and changes nothing about how the base program runs until a guest actually asks for one of the extended features.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 | Windows 11 23H2 or later |
| CPU | 64-bit x86 with VT-x or AMD-V | 4 cores with nested virtualization enabled in BIOS |
| RAM | 4 GB host memory | 16 GB or more for multiple guests |
| Network | Standard Ethernet or Wi-Fi adapter | Gigabit Ethernet for PXE boot and RDP sessions |
| Storage | 500 MB free for the pack files | SSD with free space for guest disks and snapshots |
| VirtualBox | VirtualBox 7.0.x installed | Matching 7.0.x build of both core and pack |

## What It Does

* Passes USB 2.0 and USB 3.0 devices through to a running guest, so dongles, tokens, and test hardware appear inside the VM.
* Serves a guest's display over VirtualBox RDP, letting you connect to a headless VM from another machine on the network.
* Boots a guest from the network using PXE, which is how you image or provision a VM without attaching an ISO.
* Encrypts virtual disk images with AES so a copied VDI file cannot be read without the passphrase.
* Unlocks the extended virtual hardware profiles that VirtualBox hides when no extension pack is present.
* Ties the pack to the exact VirtualBox build, refusing to load on a mismatched version.

## Why It's Useful

If you test software that talks to a physical device, VirtualBox without the pack simply cannot see that device. A USB security key, a serial adapter, a phone in debug mode: they stay on the host while the guest sits there wondering where the hardware went. The pack hands the device to the guest, and the test you were trying to run finally runs.

Headless servers are the other common case. A VM running on a box in the corner has no monitor, and VirtualBox RDP gives you the console without installing a full remote desktop stack inside the guest. For lab machines that get reimaged weekly, PXE boot means you never touch a USB stick.

Disk encryption matters when a VDI leaves your control, whether it goes to a colleague, a shared drive, or a backup. Without encryption, anyone who copies the file can mount it. With it, the file is useless without the passphrase you set.

## Getting Started

1. Confirm your installed VirtualBox version by opening Help > About in the VirtualBox Manager, then note the exact 7.0.x build number.
2. Download the Extension Pack file that matches that build from the Oracle VirtualBox downloads page.
3. In the VirtualBox Manager, open File > Preferences > Extensions, click the add icon, and select the downloaded pack file.
4. Accept the license prompt and enter your administrator credentials when Windows asks for elevation.
5. Select a VM, open Settings > USB, and enable the USB 2.0 or 3.0 controller to confirm the pack is active.
6. Start the VM and check that a plugged-in USB device appears in the guest's device list.

## Common Tasks

**Attach a USB device to a running guest.** With the VM running, use Devices > USB and pick the device from the list. It detaches from the host and attaches to the guest until you unplug it or shut the VM down.

**Connect to a headless VM over RDP.** In the VM's Settings > Display, enable Remote Display and set a port. Then point any RDP client at the host's address and that port.

**Boot a VM from the network.** Open Settings > Network, switch the adapter to Bridged, and enable the PXE boot option under System > Boot Order. Start the VM and it will request an address from your network's boot server.

**Encrypt a virtual disk.** In the VirtualBox Manager, open the VM's Settings > Storage, select the disk, and choose Encrypt. Set a passphrase and confirm; the disk is re-encrypted in place.

## FAQ

### Does the Extension Pack version have to match my VirtualBox version exactly?

Yes. VirtualBox checks the pack's build string at load time and refuses packs that do not match the core build. If you update VirtualBox, remove the old pack and install the matching one.

### Can I use the pack on a machine that already has another hypervisor installed?

It can coexist with other hypervisors, but only one can own the hardware virtualization extensions at a time. If a guest refuses to start, check that Hyper-V or another hypervisor is not holding VT-x.

### What happens to my encrypted disks if I uninstall the pack?

The disks stay encrypted. Removing the pack does not decrypt them, and you will need to reinstall the matching pack or use VirtualBox's disk utility to unlock them again.

### Does USB passthrough work with USB hubs and composite devices?

Simple hubs and most composite devices work, but the guest sees the device as the host presents it. Devices that re-enumerate on connect, such as some modems, may need to be detached and reattached inside the guest.

## Notes

VirtualBox is a trademark of Oracle Corporation. Virtualbox Extended Pack 7 refers to the official Oracle VM VirtualBox Extension Pack for the 7.x series; this page is informational and is not affiliated with or endorsed by Oracle.