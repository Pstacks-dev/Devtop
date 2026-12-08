# WinGet packaging

DevTop is packaged as a **portable Windows x64 CLI**. The Windows release workflow builds
`devtop.exe`, calculates its SHA-256, and attaches the binary plus the three WinGet manifest
files to each tagged GitHub release.

## First publication

The first package version must be submitted to the
[WinGet Community Repository](https://github.com/microsoft/winget-pkgs) and accepted before
the automated update action can update it.

1. Create and publish a version tag (for example, `v0.1.0`) after the release workflow is merged
   into the default branch.
2. Open that GitHub release and download the three files under its `manifests/` assets.
3. Submit those manifest files as the initial `Pstacks.DevTop` package to
   `microsoft/winget-pkgs` and wait for the PR to be accepted.
4. Create a GitHub personal access token with public repository access and save it in this
   repository as the Actions secret `WINGET_TOKEN`.
5. For each later release, run **Actions → Publish to WinGet → Run workflow** and enter its
   published tag (for example, `v0.1.1`).

The update workflow uses WinGet Releaser to open a pull request against Microsoft's community
manifest repository. It does not publish directly or bypass Microsoft's review.

## Install command

Once the first package version has been accepted and indexed by WinGet:

```powershell
winget install --id Pstacks.DevTop -e
```

Then start DevTop with:

```powershell
devtop
```
