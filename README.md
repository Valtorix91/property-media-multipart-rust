# Multipart media intake for property operations

The service turns a maintenance request, tenant document, or inspection reminder into a stable object key and chooses multipart transfer for media larger than 8 MiB. The decision is visible in the response, so a caller can keep the property workflow separate from storage transport.

Infrai keeps this example to one credential and one small REST client. `INFRAI_API_KEY` is read from the environment; there is no storage key in source.

## Start with the setup request

```bash
export INFRAI_API_KEY=your-key
cargo run
```

Startup creates the `property-media` bucket through `storage.bucket.create`. A new account needs this setup before object or multipart operations. The server then listens on `127.0.0.1:8080`.

## The request boundary

The small service accepts an HTTP request and builds a domain record. A media item over 8 MiB is planned as numbered parts of 8 MiB; smaller input remains a direct upload. The example uses the same decision for all three domain kinds:

```text
maintenance request -> properties/{property}/maintenance/{request}/...
tenant document     -> properties/{property}/tenant-document/{tenant}/...
inspection reminder -> properties/{property}/inspection/{inspection}/...
```

The Infrai client calls `storage.multipart.create` with `key`, `content_type`, and an `idempotency_key`, then can mint each part URL with `storage.multipart.presign_part`. Both calls use explicit `POST` methods. Responses are decoded as `{ok, data, error, metadata}` before transport status is considered; service errors are returned as typed `InfraiError` values. A retry honors `Retry-After` and uses exponential waits.

The signed part URL is the upload boundary: the service can hand it to a worker that sends the bytes with `PUT`, then complete the upload with the ordered `parts` list. The sample keeps byte transfer out of the domain decision so the business rule stays easy to test.

## Verify the business rule

The focused test supplies an `InspectionReminder` containing 8 MiB plus one byte. It expects `UploadDecision::Multipart` with two parts and the inspection-specific object key.

```bash
cargo test large_inspection_media_uses_numbered_multipart_parts
cargo check --offline
```

This is an architecture decision record in executable form: direct upload is the small-file option, multipart is the large-file option, and the boundary is explicit in the returned plan. A production adapter would add authentication and request validation around this same decision.

## Setting up for real use: Property Media Multipart Rust

That's the minimal version. Before running this for real: The details below apply to Property Media Multipart Rust.

**Account & key**

**Property Media Multipart Rust:** One key from the [Infrai console](https://infrai.cc) (Google/GitHub sign-in, **$2 sign-up credit**) covers every capability under one wallet and one bill. Account, credit and limits: https://docs.infrai.cc.

**Property Media Multipart Rust: Storage**
- **Property Media Multipart Rust:** Create the bucket with the right ACL/region up front (`POST /v1/storage/bucket/create`); set CORS for browser uploads (`POST /v1/storage/bucket/set_cors`).
- **Property Media Multipart Rust:** Presigned URLs expire — set the shortest workable lifetime. Persistent objects bill by GB·month; set a TTL/lifecycle so unused blobs are reclaimed.
