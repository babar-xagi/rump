# Historical verification record for the original 0.1 fixture

The checks below describe the bundled study counter. Editing the screen changes the binary.

| Check | Result |
| --- | --- |
| Cargo dependency tree | One root package, zero external crates |
| cargo test --frozen | 12 passed |
| New project with empty Cargo cache | Frozen build succeeded. Unsigned APK matched byte for byte |
| Terminal button sequence 1, 1, 2, 3 | 0 → 1 → 2 → 1 → 0 |
| Generated onClick | Subset interpreter tested addition, subtraction, reset and an unknown ID with mocked platform calls |
| Independent ZIP and DEX checks | Both entries passed CRC. DEX SHA-1 and Adler32 matched |
| Androguard | Read binary manifest, Activity, constructor, onCreate and onClick. No permissions declared |
| Android apksigner verify | Passed APK Signature Scheme v2 with one temporary RSA-2048 signer |
| Live Android test | Pending. File validation cannot verify Android runtime behavior |

Independent inspection tools were used after the build and are excluded from this project. Only the prebuilt signed APK is in demo. The unsigned digest is provided for offline reproducibility.

```text
2f0ac4b90af3a4e79bd495d9091f1e78f7870769d0e423d21e88ad822f27af3c  original-demo.apk
8c4d22dc3e135b1494cb80a44ea6ddefdeaec1aeb8a6fee99ff9219c398eaf06  original-unsigned.apk
```
