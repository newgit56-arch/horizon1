# Starling native mod build backend

This branch contains the GitHub Actions worker expected by the Starling compile gateway. The workflow entrypoints are also registered on the repository's default branch (`main`), because GitHub requires `workflow_dispatch` workflows to exist there; the gateway dispatches builds against `starling-mod-builds`.

## Source pin

`versions.json` pins Starling 0.9.0 to the exact source commit used by both cache preparation and player builds. Update that pin only when intentionally moving the build to a new Starling source revision, then rebuild the base cache.

The workflow fetches mod bytes from the gateway's private request endpoint at `/v1/github/<ask>`. It does not put request contents or credentials in GitHub releases. The workflow uploads a short-lived `result` artifact containing `status.json` and, on success, `libhorizon_android.so`.

## Gateway deployment configuration

Deploy the matching `packaging/android/mod_build_gateway.py` from the `newgit56-arch/starling` repository with these environment values:

- `GITHUB_BUILDS_REPO=newgit56-arch/horizon1`
- `GITHUB_BUILD_REF=starling-mod-builds`
- `GITHUB_BUILD_WORKFLOW=build.yml`
- `GITHUB_VERSIONS=0.9.0` (so 0.9.0 requests are routed to GitHub runners)

Keep the existing secure gateway settings for `GATEWAY_PUBLIC_URL`, `STATE_DIRECTORY`, and the GitHub token credential. The GitHub token must be able to dispatch Actions workflows, read workflow runs/artifacts, and read repository contents in this repository. Do not put that token in workflow inputs or commit it.

The launcher must continue to use the public HTTPS gateway URL. Do not change its build-server URL until this gateway deployment is actually live.

## One-time cache setup

Open the Actions tab, select **base**, choose **Run workflow**, select branch `starling-mod-builds` in the branch dropdown, and enter `0.9.0`. This creates the cache key used by player builds. The cold base build can take a long time; wait for it to finish successfully before testing a mod build.

## Build flow

The gateway dispatches `build.yml` with `ask`, `version`, and `gateway`. The workflow downloads the corresponding sealed request from the gateway, compiles it in the isolated runner, and uploads the `result` artifact. The gateway then verifies the artifact and serves the library to the launcher.

This branch is not live merely because these files exist: the gateway deployment and initial base-cache workflow are required.
