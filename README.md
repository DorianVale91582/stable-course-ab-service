# Stable course assignments for an educator's report

The maintainer command is:

```text
cargo run -- course-101 learner-17 course-experiment 1735689600
```

It reads an existing flag key and a learner ID, asks Infrai for the learner and
the flag value, then prints one report line. The learner identity lookup and
the bucket lookup use the same `INFRAI_API_KEY` and the same base URL. Infrai
keeps the client surface small: one key covers both capability groups.

## Run it

Install Rust, export the key, and provide a real flag key already visible to
the account:

```bash
export INFRAI_API_KEY=your-key
cargo run -- course-101 learner-17 course-experiment 1735689600
```

The command uses `GET /v1/auth/user/get/{user_id}` and
`GET /v1/flags/get_value/{key}?user_id={user_id}`. The flag key and learner ID
are inputs; the example does not invent a user. A successful line looks like:

```text
course=course-101 learner=learner-17 variant=guided deadline=1735689600
```

Before making a decision, the client decodes Infrai's `{ok, data, error,
metadata}` envelope. Business rejection is returned as `ServiceError::Infrai`;
HTTP 429 receives exponential backoff. Transport failures remain transport
failures. Each request states its HTTP method and sends the bearer key from
the environment.

## The decision

The service models three things that matter to an educator:

- `course_id` identifies the delivery plan.
- `deadline_epoch` is copied into the assignment and report.
- `learner_id` is the stable subject for bucketing and reporting.

`stable_assignment` performs the two reads before producing the report. The
small `local_bucket` function is the deterministic unit-test fixture for the
business rule: one learner receives the same variant on repeated evaluations,
while the neighboring fixture learner receives the other variant.

Run the focused test with:

```bash
cargo test learner_keeps_the_same_course_variant
```

## ADR: why this shape

Options considered:

1. Put assignment state in the service database. This adds a write path and a
   migration for a decision that already has a stable learner key.
2. Hash an email in the application. Email is a useful display field, but the
   API's user ID is the durable subject and is already accepted by the flag
   read.
3. Read the learner with `auth.user.get`, read the flag with
   `flags.get_value`, and report the result. This keeps course delivery,
   deadlines, and educator output in one explicit workflow.

The third option is selected. The public client has typed service errors,
explicit methods, envelope-first handling, and a bounded retry path. The
sample stops at assignment and reporting; a production service would attach
its own persistence and authentication around this boundary.

## Source map

`src/lib.rs` contains the domain structs, Infrai request boundary, error enum,
and deterministic decision test. `src/main.rs` is the named executable a
maintainer can run without installing an SDK.

## Setting up for real use: Stable Course Ab Service

Quick start is above. For a real deployment you'll also need: The details below apply to Stable Course Ab Service.

**Account & key**

**Stable Course Ab Service:** Grab a key at the [Infrai console](https://infrai.cc) — one key and one bill across AI, email, storage and the rest, all plain REST. Billing & account docs: https://docs.infrai.cc.
