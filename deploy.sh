#!/bin/bash
# Static site: the built WASM (web/pkg) is committed; Hostio updates the checkout before this runs. Nothing to build here.
set -euo pipefail
echo "nestio: static site, nothing to build ($(git rev-parse --short HEAD))"
