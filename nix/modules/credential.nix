# flume's own shapes of a credential in Nix: flume-core's
# `shaped_as_credential` (crates/flume-core/src/own.rs), which refuses a
# program's own setting shaped as a credential
# (a-programs-own-settings-are-given-under-its-name-and-taken-whole-for-each-key),
# so a string of services.flume.settings shaped as one never reaches the
# store, which every user reads. A string is shaped as a credential
# where it holds an issuer's prefix opening a run of sixteen or more of a
# token's characters, a private key's opening, a JSON web token, or a run
# of 32 or more mixing upper case, lower case and digits apart from any
# variable it names, a whole hash and a date and time, or where its key is named as a secret's and it names
# no variable. Both are held to one table of cases,
# crates/flume-core/tests/credential-shapes.json (nix/tests/credential.nix).
#
# The text is read as its runs of a token's characters, letters, digits,
# `_` and `-`, each with the one character after it: a run opens at the
# text's start or after a character that is no token's and no `.`.
{ lib }:
let
  inherit (builtins)
    elemAt
    genList
    head
    length
    stringLength
    substring
    ;
  inherit (lib) any hasPrefix hasSuffix;

  # The issuers' prefixes a token opens with, as weir finds them for own.rs.
  prefixes = [
    "sk-"
    "ghp_"
    "gho_"
    "ghu_"
    "ghs_"
    "ghr_"
    "github_pat_"
    "glpat-"
    "xoxb-"
    "xoxp-"
    "xoxa-"
    "xoxr-"
    "xoxs-"
    "xapp-"
    "AKIA"
    "ASIA"
    "AIza"
    "ya29."
    "npm_"
    "pypi-"
    "hf_"
    "sk_live_"
    "rk_live_"
  ];

  # The endings of a key's name, in lower case with `_` and `-` taken out,
  # whose value is a secret, own.rs's SECRET_NAMES.
  secretNames = [
    "token"
    "secret"
    "password"
    "passwd"
    "apikey"
    "privatekey"
    "accesskey"
    "clientsecret"
    "authorization"
    "credentials"
  ];

  characters = lib.stringToCharacters;
  is = class: c: builtins.match class c != null;
  named = is "[A-Za-z0-9_]";
  opensName = is "[A-Za-z_]";

  # A variable's name, as an account's `env` reads one.
  isName = name: name != "" && opensName (substring 0 1 name) && lib.all named (characters name);

  first = substring 0 1;
  last = text: substring (stringLength text - 1) 1 text;
  isToken = is "[A-Za-z0-9_-]";

  # `text` with a blank for each match of `form` that `whole` takes, given
  # the character before it and the one after it, "" at an end.
  without =
    form: whole: text:
    let
      parts = builtins.split "(${form})" text;
      at = k: elemAt parts k;
    in
    lib.concatStrings (
      genList (
        k:
        if k / 2 * 2 == k then
          at k
        else
          let
            match = head (at k);
            before = if at (k - 1) == "" then "" else last (at (k - 1));
          in
          if whole before match (first (at (k + 1))) then " " else match
      ) (length parts)
    );

  # `text` with own.rs's public forms put out of it: a whole hash of
  # exactly its length, and a date and time that opens a run.
  withoutPublicForms =
    text:
    without "[0-9]{8}T[0-9]{6}Z"
      (
        before: _: after:
        !(isToken before) && after == "-"
      )
      (
        without "sha256-[A-Za-z0-9+/]{43}=|sha384-[A-Za-z0-9+/]{64}|sha512-[A-Za-z0-9+/]{86}==" (
          before: match: after:
          !(isToken before)
          && before != "."
          && after != "="
          && (hasSuffix "=" match || !(is "[A-Za-z0-9+/_-]" after))
        ) text
      );

  # The runs of `text`, letters, digits, `_` and `-`, each with the one
  # character after it, and the variables between them.
  read =
    text:
    let
      # Each run of `text`, with the character after it, "" after the last.
      parts = builtins.split "([^A-Za-z0-9_-])" text;
      count = (length parts + 1) / 2;
      run = k: elemAt parts (2 * k);
      after = k: if 2 * k + 1 < length parts then head (elemAt parts (2 * k + 1)) else "";
      runs = genList (k: k) count;
      # A `$` after run `k` naming a variable: `${NAME}`, which is all of
      # run `k + 2`, or `$NAME`, which opens run `k + 1` up to its first
      # `-`.
      braced =
        k:
        after k == "$"
        && run (k + 1) == ""
        && after (k + 1) == "{"
        && after (k + 2) == "}"
        && isName (run (k + 2));
      bare = k: after k == "$" && k + 1 < count && opensName (first (run (k + 1)));
      variable = k: braced k || bare k;
    in
    {
      inherit
        after
        bare
        braced
        count
        run
        runs
        variable
        ;
    };

  shaped =
    name: text:
    let
      inherit (read text)
        after
        count
        run
        runs
        variable
        ;

      # Whether run `k` stands on its own, not after a `.`.
      opens = k: k == 0 || after (k - 1) != ".";

      prefixed = any (
        k:
        opens k
        && any (
          prefix:
          if hasSuffix "." prefix then
            run k == lib.removeSuffix "." prefix
            && after k == "."
            && k + 1 < count
            && stringLength (run (k + 1)) >= 16
          else
            hasPrefix prefix (run k) && stringLength (run k) - stringLength prefix >= 16
        ) prefixes
      ) runs;

      privateKey = lib.hasInfix "-----BEGIN" text && lib.hasInfix "PRIVATE KEY-----" text;

      webToken = any (
        k:
        opens k
        && hasPrefix "eyJ" (run k)
        && after k == "."
        && k + 2 < count
        && run (k + 1) != ""
        && after (k + 1) == "."
        && run (k + 2) != ""
      ) runs;

      other = read (withoutPublicForms text);

      # Each run, with every public form and every variable put out of it.
      apart =
        k:
        if k >= 2 && other.braced (k - 2) then
          ""
        else if k >= 1 && other.bare (k - 1) then
          let
            whole = other.run k;
          in
          substring (stringLength (head (lib.splitString "-" whole))) (stringLength whole) whole
        else
          other.run k;
      mixed = any (
        k:
        let
          chars = characters (apart k);
        in
        length chars >= 32 && any (is "[A-Z]") chars && any (is "[a-z]") chars && any (is "[0-9]") chars
      ) other.runs;

      stripped = builtins.replaceStrings [ "_" "-" ] [ "" "" ] (lib.toLower name);
      secretNamed =
        any (secret: hasSuffix secret stripped) secretNames && text != "" && !(any variable runs);
    in
    prefixed || privateKey || webToken || mixed || secretNamed;
in
{
  inherit prefixes secretNames shaped;
}
