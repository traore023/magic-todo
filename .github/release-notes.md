**Magic To-Do** is a tiny floating bubble that keeps today's tasks in sight: a badge shows how many are left, and a click opens the list. It also sends gentle reminders and screen breaks. No account, no cloud, no telemetry: your data stays on your computer.

## Which file do I download?

| Your computer | Download |
| --- | --- |
| Mac with an Apple chip (M1, M2, M3, M4…) | [Magic-To-Do-{{version}}-macOS-Apple-Silicon.dmg]({{download}}/Magic-To-Do-{{version}}-macOS-Apple-Silicon.dmg) |
| Mac with an Intel processor | [Magic-To-Do-{{version}}-macOS-Intel.dmg]({{download}}/Magic-To-Do-{{version}}-macOS-Intel.dmg) |
| Windows 10 or 11 | [Magic-To-Do-{{version}}-Windows-Setup.exe]({{download}}/Magic-To-Do-{{version}}-Windows-Setup.exe) |
| Linux, any distribution | [Magic-To-Do-{{version}}-Linux.AppImage]({{download}}/Magic-To-Do-{{version}}-Linux.AppImage) |
| Linux: Ubuntu, Debian | [Magic-To-Do-{{version}}-Linux.deb]({{download}}/Magic-To-Do-{{version}}-Linux.deb) |
| Linux: Fedora, openSUSE | [Magic-To-Do-{{version}}-Linux.rpm]({{download}}/Magic-To-Do-{{version}}-Linux.rpm) |

**Not sure which Mac you have?** Click the Apple menu (top-left corner of the screen) → **About This Mac**. "Chip: Apple M…" means an Apple chip; "Processor: … Intel" means an Intel processor.

The two *Source code* files at the bottom of this page are for developers: you don't need them.

**Already using Magic To-Do?** Install the new version over the old one: your tasks and settings are kept.

## What's new

{{changes}}

## First launch

The installers are not code-signed yet, so your system will warn you the first time.

**macOS:** open the app once, then go to System Settings → Privacy & Security and click **Open Anyway**. If macOS says the app is "damaged", run this in Terminal and open it again:

```bash
xattr -dr com.apple.quarantine "/Applications/Magic To-Do.app"
```

**Windows:** on the "Windows protected your PC" screen, click **More info**, then **Run anyway**.

**Linux:** for the AppImage, make it executable first: `chmod +x Magic-To-Do-{{version}}-Linux.AppImage`.

Magic To-Do lives in the menu bar (macOS) or the system tray (Windows, Linux). Quit it from there.

See the [changelog](https://github.com/{{repo}}/blob/v{{version}}/CHANGELOG.md) for the full history.
