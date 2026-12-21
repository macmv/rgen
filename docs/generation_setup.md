# Terrain Generation Setup

Terrain generation is driven through Rust. All of the code for the terrain generator is in the
`rgen` directory at the root of this repository.

## Getting started

First, you'll need to install [Rust](https://www.rust-lang.org/tools/install). Any relatively recent
version should work.

Then, once you have rust installed, open up a terminal in the nested `rgen` directory in this
project. Build the project by running `cargo build`.

If this works, you can move onto the next step. If it failed, then take a look at the
"troubleshooting" section below. to hit errors:

## Hooking up the terrain generator to the mod

We use MultiMC when developing the terrain generator. So, create a new MultiMC instance for 1.12.2,
and install forge and the RGen mod. See the `basic_setup.md` file for compiling and installing the
mod.

Once you have a MultiMC instance, open up the "minecraft folder" for it, and copy the path to that 
folder. This path on my linux machine looks like this (I called my instance `1.12.2-rgen`):
```
~/.local/share/multimc/instances/1.12.2-rgen
```

On MacOS, it'll look like this (I have the MultiMC app on my desktop):
```
/Users/macmv/Desktop/MultiMC.app/Data/instances/1.12.2-rgen
```

Now build the dev jar. From the root of the project, run:
```
./gradlew build
```
This builds the rust library as well, and the jar remembers where it is, so there is nothing to link
up by hand (and nothing for MultiMC to clear). Copy `build/libs/rgen-1.0.jar` into the `mods` folder
of the instance. The jar only works on the machine that built it. See `advanced_setup.md` for more.

Now start the multimc instance. Make a new creative world called "1", give it the seed "1", and set
the world type to "RGen". Open up the world, and assuming everything worked, you should be looking at
the RGen terrain.

If you change the rust code, rebuild the jar, or run `/reload` in game. To regenerate chunks that
already exist, delete the `region` folder in the world's save directory.

## Troubleshooting

```
$ cargo build
command not found: cargo
```
You didn't install rust, or rust isn't in your PATH.

```
$ cargo build
error: could not find `Cargo.toml`
```
You didn't `cd` into the `rgen` directory before running `cargo build`.

**Game crashes**
```
This is a dev jar, and the library it was built against is gone
```
The jar was built on another machine, or `rgen/target` was cleaned. Rebuild the jar with
`./gradlew build`.
