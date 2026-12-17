# EXTREME-COMMITTED-OUTPUT

Find tracked compiler output, built libraries, scratch files, run logs, and absolute home-directory paths.
Remove those generated files from the tree and ignore the same kinds in `.gitignore`.
Keep sources and hand-written summaries. If a script or the gate reads a removed file, point it at a rebuild or drop the read.
Do not copy lines from removed files into new text. Then run `tools/gate.sh`.
