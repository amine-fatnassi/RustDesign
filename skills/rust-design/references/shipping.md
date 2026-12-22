# Shipping

## Your username is in the exe
Panic messages keep full source paths, so a normal release build contains `C:\Users\<name>\.cargo\...` hundreds of times. `strip = true` doesn't remove them. Build the public one like this (Git Bash):

```bash
X=$'\x1f'   # separates the flags
CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$(cygpath -w ~/.cargo)=cargo${X}--remap-path-prefix=$(cygpath -w ~/.rustup)=rustup${X}--remap-path-prefix=$(cygpath -w "$PWD")=app" \
CARGO_TARGET_DIR=target-public cargo build --release --locked
grep -aoi "$(whoami)" target-public/release/app.exe | wc -l    # should be 0
```
Different flags rebuild everything, so a separate target folder keeps daily builds fast.

## Before a repository goes public
- Search the code and the exe for names, email addresses, keys and local paths.
- Look at every screenshot. Account names, other people's names and file paths are easy to miss. Take them from a copy that prints placeholder names; don't add that switch to the app.
- Commits show an email address. GitHub offers a no-reply one.
- Ignore `target`, the exe and test output.
- Keep font and icon licences next to the files.
- If the app uses someone else's service or trademarks, say it's unofficial, and tell the owner that the service could object.

## The release
- Test the exact file you upload, then download it back and compare its hash.
- An unsigned exe can bring up a Windows warning. Say so in the notes instead of letting people wonder.
- Notes start with what changed for the person using it, then how to update and whether settings are kept.
