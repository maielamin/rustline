# Security

Rustline will change source code on someone's computer, so its limits come first.

## Rules for the tool

Rules 1 to 4 and rule 6 are built in. Tests cover rules 1 to 4. For rules 5 and 7, the tool has no code that uses a network or runs Git.

1. **Stay inside the project.** Resolve the real path first, then refuse anything outside the folder the person opened. This includes `..` and links that point elsewhere.
2. **Change one value.** Replace a number with a number, inside the limits the app sets. Never write free text into code.
3. **Refuse if unsure.** If the file changed since the app was built, or the number is not a plain `.px(px(8.))`, stop and say so.
4. **Always allow undo.** Undo puts the file back exactly as it was.
5. **Stay on this computer.** No accounts, tracking or network calls. Any local connection accepts this computer only and needs a one time token.
6. **Development only.** The editing code is left out of release builds.
7. **Never commit, push or merge.** A person does that.

## Rules for this repo

These work now.

- `scripts/check_repo.py` blocks common kinds of key, private key files, `.env` files, email addresses and personal folder paths.
- It runs before each commit once hooks are on, and on GitHub for each pull request and each change to `main`.
- The commit check also blocks an author email that is not a GitHub private address.

It matches known patterns, so it can miss things. Read your changes before you push. If a key does get out, cancel it first, then clean up.

## Report a problem

Please do not open a public issue. Use **Security > Report a vulnerability** on this repo's GitHub page.
