# Backend Project Context

## Workspace Purpose

This BMAD workspace owns backend-specific context, planning, stories, and implementation artifacts for the Rust service in `coffee-stamp-book-rust/`.

The canonical shared product documents remain at the repository root:

- `../../_bmad-output/planning-artifacts/prd.md`
- `../../_bmad-output/planning-artifacts/ux-design-specification.md`
- `../../_bmad-output/planning-artifacts/architecture.md`

This backend workspace should derive from those documents, not replace them.

## Scope

- Rust gateway architecture and migration planning
- Auth exchange, JWT issuance, backend DTOs, and service boundaries
- Backend stories, sprint plans, and implementation artifacts
- Brownfield migration from the current backend reality to the target architecture

Out of scope for this workspace:

- Flutter UI structure and presentation concerns
- Root product scope changes without updating the shared root BMAD first

## Current Repository Reality

- The folder already exists as `coffee-stamp-book-rust/`.
- The current codebase includes an Axum service with a legacy controller/service/repository layout.
- The current service is still wired to MongoDB.
- The saved shared architecture targets a Rust gateway that fronts Firebase Auth, exchanges Rust JWTs, and uses Firestore-backed data access patterns.

Treat this as a brownfield migration workspace.

## Target Architecture Summary

- Rust as the primary application backend and API gateway
- Firebase ID token verification in Rust
- Rust-issued JWTs for authenticated backend access
- Firestore-backed data model and repository boundary
- Cloud Run deployment
- Standardized API envelopes and `snake_case` backend contracts

## Backend Boundary Rules

- Rust owns authorization, trust-state transitions, sensitive validation, duplicate checks, and catalog mutation rules.
- Firebase Auth is the identity provider, not the business-logic layer.
- Firestore stores records, but Rust owns the rules.
- Legacy MongoDB concepts must not leak into the new boundary model once migration begins.

## Immediate Backend Priorities

1. Define the brownfield migration plan from MongoDB/controller-service layout to the target Rust gateway shape.
2. Establish Firebase token verification and Rust JWT exchange as the new auth boundary.
3. Lock the first Rust DTO and API envelope contracts for frontend/backend integration.
4. Replace legacy persistence assumptions with Firestore-backed repository interfaces.

## Handoff Guidance For Backend BMAD

- Use this workspace for backend-only planning and migration stories.
- Treat the root architecture as the source of truth for service boundaries.
- Any contract change that affects Flutter must be surfaced as a shared frontend/backend dependency.
