# Starling native mod build backend

This branch contains the GitHub Actions worker that compiles native mods for Starling 0.9.0. The public request endpoint is a Cloudflare Worker in the Starling repository; GitHub Actions runners perform the expensive compilation.

## Source pin

`versions.json` pins Starling 0.9.0 to the exact source commit used by both cache preparation and player builds. Update that pin only when intentionally moving the build to a new Starling source revision, then rebuild the base cache.

## Request and result flow

1. Starling posts the raw native-mod bundle to the Worker at `POST /v1/build?version=0.9.0`.
2. The Worker stores the bundle in R2, creates a one-time upload token, and dispatches this repository's `build.yml` workflow.
3. The runner downloads the bundle from `GET /v1/github/<ask>`, compiles it in the isolated sandbox, and posts its status and library back to the Worker.
4. The Worker verifies the library's byte size and SHA-256 before serving `GET /v1/job/<job>/lib` to Starling.

The workflow does not need a public gateway VM or a GitHub release artifact download. The short-lived Actions artifact is retained only as a debugging fallback when a successful build completes.

## Worker deployment

The matching Cloudflare Worker source and deployment instructions are in `newgit56-arch/starling/packaging/android/cloudflare-worker/`. Deploy it with the name `starling-compile` and configure its GitHub token as a Cloudflare Worker secret. The token needs Actions read/write and Contents read on `newgit56-arch/horizon1`; never put it in source or workflow inputs.

The Worker must be reachable at the HTTPS origin Starling uses. The current published endpoint is `https://starling-compile.starling-client.workers.dev`. If deploying under another Cloudflare account/subdomain, set that URL as Starling's custom native-mod build server.

## Base cache

The `base` workflow is triggered automatically when `starling-mod-builds` changes. It prepares the pinned game's clean cache and stores it under `base-<COMMIT>`. Wait for this run to finish successfully before testing player builds. A failed base run means player builds will fail at cache restore or sandbox setup.

## Security

The Worker generates a separate, unguessable upload token for each request. It is passed to the matching Actions run and authorizes only that request's status and library upload. Keep the GitHub credential in Cloudflare secrets. Add Cloudflare rate limiting to `POST /v1/build` and an R2 lifecycle rule for temporary `mods/` and `results/` objects before public use.
