RETIRED — DO NOT FOLLOW

This is a historical guide for an earlier local/self-hosted runner plan. It is no longer supported. Brightdesk Engine verification now runs only on GitHub-hosted GitHub Actions runners. Do not create a UTM virtual machine, install a local runner, register a personal computer, or run any local Brightdesk CI commands. Use the GitHub Actions workflows instead.

---

# Set up no-cost x64 test runners from an Apple silicon Mac

**Purpose:** run Brightdesk Engine's real Linux x64 and, later, Windows x64 native tests without GitHub-hosted runners.

This uses your Mac's own CPU, memory and storage. It does not use GitHub-hosted minutes or a paid cloud machine. It is optional and may be slow because an x64 operating system must be emulated on Apple silicon.

## What your Mac can run

[UTM](https://getutm.app/) is free and open source when downloaded directly. On Apple silicon it can emulate Intel/AMD x86-64 guests through QEMU. This is emulation, not hardware virtualization, so builds will be slower than on an actual x64 computer. UTM says architecture-mismatched guests use emulation and warns that forcing multiple cores for x86-64-on-ARM emulation is not guaranteed to be correct; leave that setting off for Linux. See [UTM's architecture guide](https://docs.getutm.app/settings-qemu/system/).

Start with **Linux x64**. It is the simpler and lighter first test. Windows x64 can be attempted later, but it is much slower and requires a valid Windows licence. UTM notes that x86-64 Windows emulation on Apple silicon has CPU-core limitations; forcing multiple emulated cores can cause instability. See [UTM's Windows guide](https://docs.getutm.app/guides/windows/). Do not use Windows ARM64 for this x64 qualification job.

## Part 1 — create a Linux x64 virtual machine

1. Download UTM from [getutm.app](https://getutm.app/). Choose the free direct download, not a paid cloud service.
2. Download the **AMD64 / x86_64 Ubuntu Server ISO** from [Ubuntu's official download page](https://ubuntu.com/download/server).
3. Open UTM and create a new virtual machine. Choose **Emulate**, not Virtualize, then choose Linux and the x86_64 architecture. Select the Ubuntu Server ISO.
4. Give the VM a sensible amount of memory and disk space without allocating most of the Mac's resources. A starting point is 4–6 GB RAM and at least 40 GB of disk. Leave the emulated CPU core count at UTM's default (normally one core for x86-64 emulation on Apple Silicon); do not enable Force Multicore for this first Linux qualification VM.
5. Install Ubuntu Server. A normal local account is enough; you do not need to connect a personal cloud account.
6. After first login, install the compiler and Git prerequisites:

```sh
sudo apt-get update
sudo apt-get install -y git curl ca-certificates build-essential pkg-config
```

Keep this VM dedicated to Brightdesk's private Engine repository. Do not use it to run workflows from untrusted public repositories.

## Part 2 — register the Linux VM with this repository

You must do this part while the Linux VM is running. GitHub requires you to have access to the actual machine. The runner registration token is time-limited (one hour), so generate it immediately before configuring the VM.

1. In GitHub, open [Brightdesk-Engine settings](https://github.com/conz20/Brightdesk-Engine/settings/actions/runners).
2. Open **New self-hosted runner**.
3. Select **Linux** and **x64**.
4. GitHub displays the current runner download and configuration commands. Follow the Linux commands shown there in order. They download and unpack the official runner, then register it to this repository.
5. GitHub's command includes a temporary registration token. **Type it only into the Linux VM when the setup command asks for it. Do not paste it into this chat, commit it, or save it in a script.** The token expires after one hour.
6. Start the runner with `./run.sh` and leave that terminal running. Wait until it says it is connected and listening for jobs. You can add it as a service later; that is not required for the first test.

The runner should appear as **Idle** under the repository's Settings → Actions → Runners page. The workflow uses GitHub's default self-hosted/Linux/x64 labels.

## Part 3 — run Linux qualification only

1. Open [Brightdesk Engine's Actions](https://github.com/conz20/Brightdesk-Engine/actions).
2. Select **Brightdesk shared language engine — manual Windows/Linux qualification**.
3. Select **Run workflow**.
4. Choose **linux** in the platform field, then start it.
5. Keep UTM and the Linux VM running until the job finishes.

The job verifies Node.js 24.22.2 and Rust 1.99.1, fetches the pinned en-AU dictionary, runs Rust tests and Clippy, builds the native Node-API addon, then checks the real dictionary through that addon.

When the VM is shut down, its runner is offline and cannot accept jobs. Start the VM and `./run.sh` before requesting another run.

## Part 4 — Windows x64 (later, optional)

This requires more setup and should wait until Linux is working.

- Create a second UTM VM and choose **Emulate** with an **x86-64 / Intel Windows 11 ISO**. Do not choose the ARM64 ISO.
- UTM's x86-64 emulation on Apple silicon is slow. Windows may require additional CPU-core configuration; UTM warns that forcing multiple emulated cores can cause instability.
- A valid Windows licence is required. Do not bypass activation or licensing.
- Install Git and Visual Studio Build Tools with the **Desktop development with C++** workload and a Windows SDK.
- Register the VM from Brightdesk-Engine Settings → Actions → Runners → New self-hosted runner → Windows → x64, following the current Windows commands shown by GitHub.
- Start the runner using `run.cmd` and leave the VM running.

When the Windows runner is online, choose **windows** in the same manual workflow. Choose **both** only after both VMs are online.

## Safety and cost

- The workflow is manual-only and runs only on the selected self-hosted OS.
- No GitHub-hosted runner minutes are used for these jobs.
- Do not expose these self-hosted runners to public repositories or untrusted workflow code.
- Never share the temporary runner token. It expires after one hour.
- The runner executes repository code on the VM. Keep the VM dedicated to this private project and avoid storing unrelated secrets in it.
- Emulated x64 results are useful OS-compatibility evidence, but they are not performance benchmarks and are not a substitute for final testing on physical x64 hardware.
- I cannot install UTM, operate the VM, or type the one-time token into your Mac from this GitHub connection. The setup needs to be performed on the Mac itself.
