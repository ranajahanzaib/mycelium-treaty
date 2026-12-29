# Architecture decisions

## Bevy ECS

Organisms are components in a headless Bevy world. Stable application IDs decouple saves and connections from ECS allocation. A separate desktop app owns the rendering world and communicates through snapshots and queued interventions.

## Fixed timestep

A 50 ms accumulator decouples simulation time from frames. Pausing clears accumulated presentation time. Single stepping runs exactly one schedule.

## Single-threaded execution

A single-threaded executor and chained systems provide a predictable order. Stable ID sorting and ordered spatial buckets prevent dependence on ECS storage order. Structural changes happen after exchange and blight processing.

## Fixed-point resources

Integer reserves and per-mille health avoid floating-point accumulation differences. The conservation ledger records production, consumption and transport loss.

## No physics

Connections represent abstract nutrient transport. Spatial buckets support local exposure queries. The simulation needs no collision solver or physics engine.

## Data flow

```text
Seed → generation → ECS organisms + graph
                    ↓
       interventions → clock → production
                    ↓
       proposals → resolution → transfer
                    ↓
         blight → health → growth
                    ↓
       canonical encoding + telemetry
                    ↓
           desktop presentation
```

## Telemetry and susceptibility

The simulation samples metrics every 20 ticks into a bounded history. Samples
include season, species counts, blight stages and quarantine-blocked edges.
The dashboard uses these samples for its charts and seasonal water averages.
Blight transmission uses deterministic integer thresholds modified by season,
species resistance and local water reserves. These values are fictional game
parameters.
