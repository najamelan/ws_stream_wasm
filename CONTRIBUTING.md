# Contributing

This repository accepts contributions. Ideas, questions, feature requests and bug reports can be filed through Github issues.

Pull Requests are welcome on Github. By committing pull requests, you accept that your code might be modified and reformatted to fit the project coding style or to improve the implementation. Contributed code is considered licensed under the same license as the rest of the project unless explicitly agreed otherwise. See the `LICENCE` file.

Please discuss what you want to see modified before filing a pull request if you don't want to be doing work that might be rejected.


## Code formatting

My code formatting style is uncommon, but it is deliberate and helps readability for me. **Feel free to contribute code formatted however you are comfortable writing it**: I'm happy to reformat when merging.

If you want your changes formatted consistently with the rest of the code, note that the style can't be reproduced with stock `rustfmt`, and running `cargo fmt` will reformat the whole crate in a different style. Instead use the `structural-formatting` branch of [my rustfmt fork](https://github.com/najamelan/rustfmt/tree/structural-formatting), built locally. It needs `rustup` (the nightly toolchain it pins is installed automatically) and `jq`:

```bash
git clone --branch structural-formatting https://github.com/najamelan/rustfmt.git
cd rustfmt
style/install.sh
```

This installs it in `~/.local/lib/rustfmt-structural`, outside of your `PATH`, so it doesn't replace your normal `rustfmt`. Then, from the root of this repository (adjust the path to where you cloned the fork):

```bash
RUSTFMT=~/.local/lib/rustfmt-structural/rustfmt ~/.local/lib/rustfmt-structural/cargo-fmt -- \
   --config-path ../rustfmt/tests/config/structural_formatting.toml --config skip_children=false
```

Add `--check` after `--` to only see the differences.


# git workflow

Please file PR's against the `dev` branch, don't forget to update the documentation.
