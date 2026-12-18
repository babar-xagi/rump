# Test a Rusroid app on Android

The APK builder is offline. ADB is an optional testing tool. The bundled demo declares minimum API 24, target API 35 and no permissions. See [observed results](verification/0.1.1.md#p00-device-run) for physical hardware coverage.

## Connect the device

1. Use a test device you control with a USB data cable. Enable USB debugging in Developer options and unlock the device.
2. If your build runs in WSL2 and the phone is connected to Windows, run Windows Platform Tools in PowerShell. This avoids passing USB through to WSL.
3. Run `adb devices -l`. Confirm the debugging prompt on the phone for your trusted computer. If Windows reports a driver error, try another port, a data-capable cable and File Transfer mode.
4. Choose the exact serial from the device list. Keep the serial and any pairing codes out of shared reports.

## Install the bundled sample

Run PowerShell from the checkout root. The following commands use Windows Platform Tools in the local QA folder used for the verification run. Set `$adb` to your own executable if you installed Platform Tools elsewhere.

```powershell
$adb = Join-Path $env:LOCALAPPDATA 'Rusroid\qa\platform-tools\adb.exe'
& $adb devices -l
$serial = 'REPLACE_WITH_SELECTED_SERIAL'
& $adb -s $serial shell getprop ro.build.version.sdk
& $adb -s $serial shell pm path --user current dev.babar.rusroid
```

If the package already exists, preserve it and check its identity first. For a clean installation, use a Windows-local copy of the APK. The `-R` flag rejects replacement of an installed app.

```powershell
$apk = Join-Path $env:TEMP ("rusroid-" + [guid]::NewGuid() + ".apk")
Copy-Item -LiteralPath .\demo\rusroid-demo.apk -Destination $apk
Get-FileHash -LiteralPath $apk -Algorithm SHA256
& $adb -s $serial install -R --user current $apk
& $adb -s $serial shell am start -W -a android.intent.action.MAIN -c android.intent.category.LAUNCHER -f 0x10200000 -n dev.babar.rusroid/.MainActivity
```

For a generated project, use `out/rusroid-demo.apk` from its own working directory and substitute the ID from `src/app.rs`. Each build uses a different identity. Do not uninstall an existing application to resolve a signature mismatch unless you explicitly intend to erase its data.

## Interaction checklist

| Step | Expected result |
|---|---|
| Cold start | Study sessions, zero, Add session, Undo one and Start over |
| Add twice, undo, reset | 1 → 2 → 1 → 0 |
| Undo at zero | −1 |
| Reset and tap Add 20 times | 20, with no duplicate increments |
| Home and return to the same task | Record the count and whether the task resumed or the Activity restarted |
| Rotate with a nonzero count | Record the value after recreation. The current demo resets to zero. |
| Increase text size and try landscape | Scroll until Start over is reachable. Restore the original settings afterwards. |

Keep a separate result for each APK digest and device configuration. Record the model and API, omitting personal identifiers. Disconnect the cable or disable USB debugging when finished.
