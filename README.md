# Backseat

A small always-on-top chatroom of AI regulars that keep you company while you work.

**Status: step 1 of 5.** The chat is scripted. Nothing is captured, and no AI is called.

## Run it

Needs Node, Rust and the Xcode command line tools.

```sh
npm install
npm run app
```

Quit with the window's close button, or Cmd+Q while it's focused. There is no Dock icon.

## Check it

```sh
npm test
npm run build
```

## Layout

- `src/chat`: the regulars, message timing and the player that releases messages
- `src/ui`: the window
- `src/demo`: scripted scenes, for step 1 only
- `src-tauri`: the desktop shell
