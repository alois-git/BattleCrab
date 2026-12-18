#!/bin/sh
# Regenerates golden.txt by running L2J Mobius CT_0_Interlude's own crypto
# classes (NewCrypt, BlowfishEngine, LoginEncryption, ScrambledKeyPair, game
# Encryption) on the fixed inputs in Golden.java.
#
#   ./generate.sh /path/to/L2J_Mobius/L2J_Mobius_CT_0_Interlude
#
# Needs only a JDK >= 22 `java` (multi-file source launch; no javac).
# The RSA key pair is freshly generated on every run, so RSA_* lines change
# while every other line is deterministic.
set -eu
CT0="$1/java/org/l2jmobius"
HERE=$(cd "$(dirname "$0")" && pwd)
WORK=$(mktemp -d)
trap 'rm -rf "$WORK"' EXIT
P="$WORK/org/l2jmobius"
mkdir -p "$P/commons/crypt" "$P/gameserver/network" "$P/loginserver/network" "$P/loginserver/controller"
cp -r "$HERE/stubs/org" "$WORK/"
cp "$CT0/commons/crypt/NewCrypt.java" "$CT0/commons/crypt/BlowfishEngine.java" "$P/commons/crypt/"
cp "$CT0/gameserver/network/Encryption.java" "$P/gameserver/network/"
cp "$CT0/loginserver/network/LoginEncryption.java" "$P/loginserver/network/"
cp "$CT0/loginserver/controller/ScrambledKeyPair.java" "$P/loginserver/controller/"
cp "$HERE/Golden.java" "$P/"
cd "$WORK" && java org/l2jmobius/Golden.java > "$HERE/golden.txt"
