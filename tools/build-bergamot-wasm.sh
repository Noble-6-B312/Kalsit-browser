#!/usr/bin/env bash
# Build the pinned Bergamot WASM runtime for Kalsit.
# Run with: bash tools/build-bergamot-wasm.sh
# Artifacts are written to the user cache, never into assets/translation.

set -Eeuo pipefail

readonly SOURCE_URL="https://github.com/mozilla/translations.git"
readonly SOURCE_COMMIT="eea6e5a80aa4ddd86d9cc35ce9a65b79aa3ab96d"
readonly EMSDK_VERSION="3.1.8"

CACHE_ROOT="${XDG_CACHE_HOME:-${HOME}/.cache}/kalsit/bergamot-build"
SOURCE_DIR="${CACHE_ROOT}/translations"
BUILD_DIR="${CACHE_ROOT}/build-wasm"
OUTPUT_DIR="${CACHE_ROOT}/output"
JOBS="${JOBS:-2}"

die() { printf 'Error: %s\n' "$*" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1 || die "Falta el comando requerido: $1"; }

for command_name in git cmake make python3 bash; do need "$command_name"; done
mkdir -p "$CACHE_ROOT" "$OUTPUT_DIR"

if [[ ! -d "${SOURCE_DIR}/.git" ]]; then
    [[ ! -e "$SOURCE_DIR" ]] || die "La ruta de caché no es un repositorio Git: $SOURCE_DIR"
    git clone "$SOURCE_URL" "$SOURCE_DIR"
fi

origin="$(git -C "$SOURCE_DIR" remote get-url origin)"
[[ "$origin" == "$SOURCE_URL" || "$origin" == "https://github.com/mozilla/translations" ]] \
    || die "Origin inesperado en la caché: $origin"

git -C "$SOURCE_DIR" fetch --no-tags origin "$SOURCE_COMMIT"
git -C "$SOURCE_DIR" reset --hard "$SOURCE_COMMIT"
[[ "$(git -C "$SOURCE_DIR" rev-parse HEAD)" == "$SOURCE_COMMIT" ]] || die "Commit Bergamot incorrecto"

# Solo las dependencias de la ruta WASM; --recursive incluye Eigen bajo ONNXJS.
git -C "$SOURCE_DIR" submodule update --init --checkout --recursive -- \
    inference/3rd_party/emsdk \
    inference/marian-fork/src/3rd_party/sentencepiece \
    inference/marian-fork/src/3rd_party/intgemm \
    inference/marian-fork/src/3rd_party/onnxjs

verify_submodule() {
    local path="$1" expected="$2" actual
    [[ -e "${SOURCE_DIR}/${path}/.git" ]] || die "Submódulo no inicializado: $path"
    actual="$(git -C "${SOURCE_DIR}/${path}" rev-parse HEAD)"
    [[ "$actual" == "$expected" ]] || die "Revisión incorrecta en $path: $actual"
}
verify_submodule "inference/3rd_party/emsdk" "2346baa7bb44a4a0571cc75f1986ab9aaa35aa03"
verify_submodule "inference/marian-fork/src/3rd_party/sentencepiece" "ae41b7740d7006596bb9257e83340b2620db9d00"
verify_submodule "inference/marian-fork/src/3rd_party/intgemm" "f7401513da71758dacce52fed1c7855549abee59"
verify_submodule "inference/marian-fork/src/3rd_party/onnxjs" "924924b08e9596b41aeebada4a172f026be95f5a"
verify_submodule "inference/marian-fork/src/3rd_party/onnxjs/deps/eigen" "fff37f4ca0397af9ed7e04f3bd6b893a1ea2b08e"

# Remove Marian's second unbounded submodule update from this build checkout only.
python3 - "${SOURCE_DIR}/inference/marian-fork/CMakeLists.txt" <<'PY'
from pathlib import Path
import sys

path = Path(sys.argv[1])
source = path.read_text(encoding="utf-8")
block = (
    "execute_process(COMMAND git submodule update --init --recursive --no-fetch\n"
    "                WORKING_DIRECTORY " + "$" + "{CMAKE_CURRENT_SOURCE_DIR})"
)
if source.count(block) != 1:
    raise SystemExit("El bloque de actualización de submódulos de Marian no coincide exactamente una vez.")
replacement = (
    "# Kalsit build: selected submodules were initialized explicitly.\n"
    "# Skip Marian's recursive update to avoid unrelated submodules."
)
path.write_text(source.replace(block, replacement, 1), encoding="utf-8")
PY

EMSDK_DIR="${SOURCE_DIR}/inference/3rd_party/emsdk"
[[ -f "${EMSDK_DIR}/emsdk" ]] || die "No se encontró Emscripten en la revisión fijada"
(
    cd "$EMSDK_DIR"
    ./emsdk install "$EMSDK_VERSION"
    ./emsdk activate "$EMSDK_VERSION"
)

run_emsdk() {
    bash -c 'source "$1/emsdk_env.sh" >/dev/null && shift && exec "$@"' \
        bash "$EMSDK_DIR" "$@"
}

mkdir -p "$BUILD_DIR"
run_emsdk emcmake cmake \
    -S "${SOURCE_DIR}/inference" -B "$BUILD_DIR" -G "Unix Makefiles" \
    -DCMAKE_BUILD_TYPE=Release \
    -DCOMPILE_WASM=ON -DGIT_SUBMODULE=OFF -DWORMHOLE=OFF \
    -DUSE_WASM_COMPATIBLE_SOURCE=ON \
    -DUSE_SENTENCEPIECE=ON -DUSE_INTGEMM=ON -DUSE_ONNX_SGEMM=ON \
    -DUSE_FBGEMM=OFF -DUSE_NCCL=OFF -DUSE_RUY=OFF -DUSE_MKL=OFF \
    -DUSE_THREADS=OFF -DCOMPILE_TESTS=OFF -DCOMPILE_UNIT_TESTS=OFF \
    -DINTGEMM_DONT_BUILD_TESTS=ON -DSPM_ENABLE_TCMALLOC=OFF

run_emsdk emmake make -C "$BUILD_DIR" -j "$JOBS"

JS_BUILD="${BUILD_DIR}/bergamot-translator.js"
WASM_BUILD="${BUILD_DIR}/bergamot-translator.wasm"
GEMM_SOURCE="${SOURCE_DIR}/inference/wasm/import-gemm-module.js"
[[ -s "$JS_BUILD" ]] || die "No se generó bergamot-translator.js"
[[ -s "$WASM_BUILD" ]] || die "No se generó bergamot-translator.wasm"
[[ -s "$GEMM_SOURCE" ]] || die "No se encontró import-gemm-module.js"

TEMP_JS="${OUTPUT_DIR}/bergamot-translator.js.tmp"
python3 - "$JS_BUILD" "$GEMM_SOURCE" "$TEMP_JS" <<'PY'
from pathlib import Path
import re
import sys

generated = Path(sys.argv[1]).read_text(encoding="utf-8")
gemm = Path(sys.argv[2]).read_text(encoding="utf-8")
pattern = re.compile(r'"env"\s*:\s*asmLibraryArg,')
generated, count = pattern.subn(
    '"env": asmLibraryArg,\n    "wasm_gemm": createWasmGemm(),',
    generated,
    count=1,
)
if count != 1:
    raise SystemExit(f"Se esperaba un punto de inserción GEMM; encontrados: {count}")
if "function createWasmGemm()" in generated:
    raise SystemExit("El parche GEMM ya aparece en el JS; se evita duplicarlo.")

generated += "\n\n" + gemm.rstrip() + "\n"
generated = generated.replace("console.log(", "Module.print(")
header = """/*
 * AUTO-GENERATED. DO NOT MODIFY.
 * Built from mozilla/translations at eea6e5a80aa4ddd86d9cc35ce9a65b79aa3ab96d.
 *
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at http://mozilla.org/MPL/2.0/.
 */

function loadBergamot(Module) {
"""
wrapped = header + "".join("  " + line for line in generated.splitlines(keepends=True))
wrapped += "\n  return Module;\n}\n"
Path(sys.argv[3]).write_text(wrapped, encoding="utf-8")
PY

python3 - "$TEMP_JS" "$WASM_BUILD" "$OUTPUT_DIR" "$EMSDK_DIR" "$SOURCE_DIR" <<'PY'
from pathlib import Path
import hashlib
import shutil
import subprocess
import sys

js_tmp, wasm_src, output_dir, emsdk_dir, source_dir = map(Path, sys.argv[1:])
js_bytes = js_tmp.read_bytes()
wasm_bytes = wasm_src.read_bytes()
if b"function loadBergamot(Module)" not in js_bytes:
    raise SystemExit("No se generó el wrapper loadBergamot(Module).")
if wasm_bytes[:4] != b"\x00asm":
    raise SystemExit("Cabecera WASM inválida.")

output_dir.mkdir(parents=True, exist_ok=True)
js_out = output_dir / "bergamot-translator.js"
wasm_out = output_dir / "bergamot-translator.wasm"
shutil.copy2(js_tmp, js_out)
shutil.copy2(wasm_src, wasm_out)

def file_info(path):
    data = path.read_bytes()
    return len(data), hashlib.sha256(data).hexdigest()

js_size, js_hash = file_info(js_out)
wasm_size, wasm_hash = file_info(wasm_out)
emcc = emsdk_dir / "upstream" / "emscripten" / "emcc"
version = subprocess.run([str(emcc), "--version"], check=True, capture_output=True, text=True).stdout.splitlines()[0]
def revision(relative):
    return subprocess.run(
        ["git", "-C", str(source_dir / relative), "rev-parse", "HEAD"],
        check=True, capture_output=True, text=True,
    ).stdout.strip()

manifest = f"""source=https://github.com/mozilla/translations
source_commit=eea6e5a80aa4ddd86d9cc35ce9a65b79aa3ab96d
submodule_emsdk={revision("inference/3rd_party/emsdk")}
submodule_sentencepiece={revision("inference/marian-fork/src/3rd_party/sentencepiece")}
submodule_intgemm={revision("inference/marian-fork/src/3rd_party/intgemm")}
submodule_onnxjs={revision("inference/marian-fork/src/3rd_party/onnxjs")}
submodule_eigen={revision("inference/marian-fork/src/3rd_party/onnxjs/deps/eigen")}
emscripten={version}
js_file={js_out.name}
js_size={js_size}
js_sha256={js_hash}
wasm_file={wasm_out.name}
wasm_size={wasm_size}
wasm_sha256={wasm_hash}
"""
(output_dir / "MANIFEST.txt").write_text(manifest, encoding="utf-8")
print(manifest)
print(f"Artefactos verificados en: {output_dir}")
PY

rm -f "$TEMP_JS"
printf '\nBuild terminado. No se copiaron artefactos a assets/translation.\n'
