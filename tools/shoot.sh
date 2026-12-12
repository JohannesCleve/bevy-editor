#!/bin/zsh
# Usage: tools/shoot.sh NAME [RUN]
# Builds a copy of the editor with tools/shot.rs (and tools/probe.rs when a RUN
# is named), runs it once, and writes NAME.png, NAME-dock.png and NAME.log to
# target/shots, or to OUT. See tools/README.md.
set -e
TOOLS=${0:A:h}
REPO=${TOOLS:h}
COPY=$REPO/target/editor-shot
OUT=${OUT:-$REPO/target/shots}
name=$1
run=$2
[[ -n $name ]] || { echo "usage: tools/shoot.sh NAME [RUN]" >&2; exit 2; }
mkdir -p $OUT

# The copy has its own package name. With the editor's name, its build would
# stand in for the editor's own in target/, and Cargo would not notice.
sed 's/^name = "bevy-editor"$/name = "editor-shot"/' $REPO/Cargo.toml > $COPY/Cargo.toml
printf '\n[workspace]\n' >> $COPY/Cargo.toml
sed 's/^name = "bevy-editor"$/name = "editor-shot"/' $REPO/Cargo.lock > $COPY/Cargo.lock
cp $REPO/rust-toolchain.toml $COPY/
rm -rf $COPY/src
mkdir -p $COPY/src
cp ${SRC:-$REPO/src}/*.rs $COPY/src/
cp $TOOLS/shot.rs $COPY/src/
mods="mod shot;"
plugins="        .add_plugins(shot::plugin)"
if [[ -n $run ]]; then
  cp $TOOLS/probe.rs $COPY/src/
  mods="mod probe;\nmod shot;"
  plugins="$plugins\n        .add_plugins(probe::plugin)"
fi
perl -0pi -e "s/\nfn main/\n$mods\n\nfn main/; s/\n        \.run\(\);/\n$plugins\n        .run();/" $COPY/src/main.rs

(cd $COPY && CARGO_TARGET_DIR=$REPO/target cargo build --offline 2>&1 | grep -E '^(warning|error)' -A5 || true)
SHOT_PATH=$OUT/$name.png PROBE=$run $REPO/target/debug/editor-shot > $OUT/$name.log 2>&1

# The right dock: the window's last 320 logical pixels, below the 42 px top bar.
scale=$(grep -o 'SHOT scale [0-9.]*' $OUT/$name.log | awk '{print $3}')
read pw ph <<< $(grep -o 'physical [0-9]*x[0-9]*' $OUT/$name.log | tail -1 | tr 'x' ' ' | awk '{print $2, $3}')
w=$(( 320 * scale )); y=$(( 42 * scale )); h=$(( ph - y )); x=$(( pw - w ))
sips -c ${h%.*} ${w%.*} --cropOffset ${y%.*} ${x%.*} $OUT/$name.png --out $OUT/$name-dock.png > /dev/null
grep -E 'WARN|ERROR|panic|PROBE' $OUT/$name.log | sed 's/\x1b\[[0-9;]*m//g' || true
