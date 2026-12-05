# Epic 6 Context: Orders and delivery tracking

<!-- Generated from planning artifacts. Regenerate with compile-epic-context if planning docs change. -->

## Goal

A signed-in user can see their orders and watch each pretend parcel move across a map, online or offline. The order's stage and the parcel's position are never stored or pushed by the server. The device works them out from four stage timestamps that are fixed when the order is created, plus the current time. Tracking therefore needs no background job and no courier feed, works from cached data, and can later move from straight-line routes to road routes without changing the data model.

## Stories

- Story 6.1: Delivery stage and position functions (pure `stage_at`, `position_at` and delivery-window formatting in `mobile/lib/core/delivery/`)
- Story 6.2: Order list and detail
- Story 6.3: Map tracking

## Requirements & Constraints

**Order timestamps (exact field names).** Every order has `created_at`, `processing_at`, `shipped_at`, `out_for_delivery_at` and `delivered_at`. The backend sets all four stage timestamps once, in the `POST /orders` transaction, and never changes them. Their order is always `created_at ≤ processing_at < shipped_at < out_for_delivery_at < delivered_at`. `delivered_at − created_at` is between 2 and 5 days. Stage progression involves no background job, cron or courier feed.

**Current stage (derived on the device):**
- The client gets the stage by comparing now with the stored timestamps. Example: when now is between `shipped_at` and `out_for_delivery_at`, the order shows "Shipped". The same rule applies at every boundary. The five stages, in order:
  1. "Order placed": before `processing_at`
  2. "Processing": from `processing_at`
  3. "Shipped": from `shipped_at`
  4. "Out for delivery": from `out_for_delivery_at`
  5. "Delivered": at or after `delivered_at`

  Each boundary instant belongs to the later stage (now == `shipped_at` is "Shipped"). The PRD states "at or after" explicitly only for `delivered_at`; the other boundaries follow from "the same rule applies at every boundary".
- The stage is a pure function of (timestamps, now), with unit tests at each boundary.
- An open order detail screen updates its stage when a boundary passes, without a refresh.
- The "delivery window" is the date range from `out_for_delivery_at` to `delivered_at`, in the device's time zone (for example "Tue 8 – Wed 9 Dec"). The order confirmation and the map/detail both show it.

**Parcel position:**
- The marker's position is a straight-line interpolation between origin and destination, by the elapsed fraction of the time from `shipped_at` to `delivered_at`. Before `shipped_at` the marker sits at the origin. The fraction is clamped to [0, 1].
- All motion is computed on the device; the server holds no parcel position. `GET /orders/{id}` returns origin, destination and the delivery window.
- If the map cannot load (offline, SDK error, or the maps kill switch is off), the detail still shows the stage and window as text, with a way to retry the map.

**Order history:**
- The list shows number, date, the stored total and the current stage, newest first.
- The detail shows lines (from snapshots), totals, the address snapshot, the stage and the map.
- The last fetched list and details are viewable offline, marked as last known state.
- A user can never read another user's order: the API returns 404 for an order they do not own.
- Order lines keep the original title, unit price and image even if the product later changes or is removed.

**Replaceability:** a later change can swap the straight-line route for road routes without changing the data model.

## Technical Decisions

- **Derived, never stored (AD-8, ADR 0033):** order stage and parcel position are not stored. There is no `status` column and no server-side parcel state.
  - The backend's `domain::delivery::plan(order_id, created_at)` returns the four timestamps: deterministic from the order id, 2–5 days in total. It also picks the origin warehouse from a fixed list of fictional warehouses, indexed by order id.
  - The client has two pure functions in `mobile/lib/core/delivery/`:
    - `stage_at(timestamps, now)`
    - `position_at(origin, destination, shipped_at, delivered_at, now)`: clamped to [0, 1], at the origin before `shipped_at`.
  - The order detail re-evaluates both on a timer set to the next boundary.
  - Road routes later replace only `position_at`'s path source.
  - Both functions need boundary unit tests.
- **Mobile stack:**
  - Flutter (stable), feature-first: `features/<f>/{data,domain,ui}` over `core/`.
  - Riverpod for state, Drift (SQLite) as the device store, `go_router` for navigation and deep links.
  - The order feature lives in `features/order` (folder names are singular). The map UI goes in `features/order/ui/map/`, the Maps integration in `core/integrations/maps/`.
  - Dart files are named `snake_case.dart`.
- **Time:**
  - The server stores timestamps as `timestamptz` UTC; JSON uses RFC 3339 with `Z`.
  - The client formats in the device time zone only at the UI edge.
  - Keep the core functions time-zone-agnostic. Only the window formatting localizes.
- **Missing values:** an absent value is a nullable or `null`, never `0`, `""` or `-1`. JSON fields are `snake_case`.
- **Notifications (Epic 7):** they are separate jobs written at `shipped_at`, `out_for_delivery_at` and `delivered_at`. They never change order data.
- **Maps kill switch:** Maps (`maps.googleapis.com`) is behind the `maps.enabled` kill switch, and turning it off degrades only the map to text.

## UX & Interaction Patterns

- **Stage tracker:**
  - Five steps, vertical on phones and horizontal on tablets, each with an icon and a label.
  - The current step is filled `primary` with bold text. The state is never shown by colour alone.
  - Stage changes on an open detail are announced to assistive technologies.
- **Map:**
  - It auto-fits origin and destination and draws the polyline in `primary`, 4 px.
  - Pins: a warehouse pin at the origin, a home pin at the destination, and a cardboard-box parcel marker.
  - On open, the marker animates from its last position to the current one over 1 s, then moves continuously. Under Reduce Motion it jumps instead of animating.
- **Text equivalent:** always visible, e.g. "About 60% of the way from the Riverside warehouse to your address", plus the stage and the window. The map is one labelled element, not a focus trap.
- **Map failure:** the stage and window show as text with "Retry map".
- **Tablet layout:** list | detail master–detail.
- **Empty states and refresh:** guest and no-orders empty states show the mascot. Pull to refresh works, and offline data shows "Last updated …".

## Cross-Story Dependencies

- **6.1** depends on the mobile scaffold (1-2). It is pure Dart with no UI or network.
- **6.2** depends on:
  - 6.1, for the stage function and window formatting
  - the orders API (5-5), which supplies the timestamps, origin/destination and snapshots
  - the offline cache (3-6)
- **6.3** depends on 6.2 and on the mobile integration gate (2-6), which provides the Maps kill switch and integration.
- **Epic 7** (delivery notifications) uses the same three stage timestamps for its push jobs.
