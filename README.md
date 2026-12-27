# Backseat

A small always-on-top chatroom of AI regulars that keep you company while you work.

**Status: step 2 of 5.** Backseat can take pictures of the window you're working in, if you allow its app, and shows you exactly what it took. Nothing is sent anywhere, and no AI is called. The chat itself is still a scripted demo.

## Run it

Needs Node, Rust and the Xcode command line tools.

```sh
npm install
npm run app   # build and open
npm start     # open the last build
```

macOS ties Screen Recording permission to the exact build, so `npm run app` resets it and you'll be asked again. Use `npm start` when nothing has changed.

`npm run dev` serves the interface alone, without the desktop side.

Quit with the window's close button, or Cmd+Q while it's focused. There is no Dock icon.

## Check it

```sh
npm test
npm run build
```

With Backseat open, this photographs its own window through the real capture path:

```sh
cargo test --manifest-path src-tauri/Cargo.toml captures_backseat -- --ignored
```

## What it can see

Only the window in front, at most once a minute, and only while Backseat's own window is on screen. Everything else is blocked:

- apps you haven't ticked, and always password managers and email apps
- browsers other than Chrome and Helium, which don't reliably say whether a window is private
- private windows, email, banking, sign-in and payment pages, and any page it can't identify
- any window while a password field is in use, or whose title suggests secrets

Site rules are lists and patterns, so an unusual bank or mail address could slip past. Pause with Control-Option-P. Pictures are only ever held in memory.

## Layout

- `src/chat`: the regulars, message timing and the player that releases messages
- `src/ui`: the window
- `src/session`: the start screen and the live session
- `src/demo`: the scripted demo
- `src-tauri/src/policy.rs`: what may be seen
- `src-tauri/src/watcher.rs`: when to look, and the only code that captures
- `src-tauri/src/platform`: macOS calls; a Windows version goes beside it
