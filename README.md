# Discord Bot Starter

A minimalist template for starting a new [Discord](https://discord.com/) bot project.

This template provides a basic Discord bot project containing a sample bot application that supports slash commands. The project is written in [Rust](https://www.rust-lang.org/) and utilizes the [serenity](https://github.com/serenity-rs/serenity) library to help create the bot application.

## Key Features

- Minimal Discord bot project written in Rust.
- Uses serenity as the library for creating the Discord bot application.
- Uses [Cargo](https://doc.rust-lang.org/cargo/) as the package manager.
- Supports formatting with [rustfmt](https://github.com/rust-lang/rustfmt) and [dprint](https://dprint.dev/) and linting with [Clippy](https://doc.rust-lang.org/clippy/).
- Fixes formatting and linting during pre-commit hooks using [Lefthook](https://lefthook.dev/).
- Preconfigured workflows for [Dependabot](https://docs.github.com/en/code-security/dependabot) and [GitHub Actions](https://github.com/features/actions).

## Usage

This guide explains how to use this template to start a new Discord bot project, from creation to deployment.

### Create a New Project

Follow [this link](https://github.com/new?template_name=discord-bot-starter&template_owner=threeal) to create a new project based on this template. For more information about creating a repository from a template on GitHub, refer to [this documentation](https://docs.github.com/en/repositories/creating-and-managing-repositories/creating-a-repository-from-a-template).

Alternatively, you can clone this repository locally to begin using this template.

### Choose a License

By default, this template is [unlicensed](https://unlicense.org/). Before modifying this template, replace the [`LICENSE`](./LICENSE) file with the license to be used by the new project. For more information about licensing a repository, refer to [this documentation](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/licensing-a-repository).

Alternatively, you can remove the `LICENSE` file or leave it as-is to keep the new project unlicensed.

### Update the Readme File

Update the content of this [`README.md`](./README.md) file with a description of the new project. For more information on adding READMEs to a project, refer to [this documentation](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/customizing-your-repository/about-readmes).

### Set Up the Tools

This template uses [rustup](https://rustup.rs/) to manage the Rust toolchain. If rustup is not installed, follow [this guide](https://www.rust-lang.org/tools/install) to install it. Then, install the toolchain with:

```sh
rustup install
```

The pre-commit hooks also need [Lefthook](https://lefthook.dev/) and [dprint](https://dprint.dev/). After installing both, register the hooks with:

```sh
lefthook install
```

For more information on Cargo, including adding dependencies or running tools, refer to [this documentation](https://doc.rust-lang.org/cargo/).

### Set Up the Bot Application

Before developing the bot application, ensure that you have set up a bot application and obtained a token to be used to access the bot. If not, refer to [this documentation](https://discord.com/developers/docs/quick-start/getting-started) for setting up a new bot application and getting the access token.

After obtaining the access token, export it as a `DISCORD_TOKEN` variable in your shell environment.

### Develop the Bot Application

Develop the bot application by modifying the files under the [`src`](./src) directory according to the project requirements. For more detailed guidance on developing the bot application, refer to the [serenity documentation](https://docs.rs/serenity) and the [Rust documentation](https://doc.rust-lang.org/).

After you're done, run the bot application using the following command:

```sh
cargo run
```

### Deploy the Bot Application

How the bot application is deployed is up to the project. The `cargo build --release` command builds it into a single executable under the `target/release` directory, which only needs the `DISCORD_TOKEN` variable set in its environment wherever it runs.
