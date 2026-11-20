# VetStream v1 benchmark gate

Date: 2026-11-20 02:03  |  Machine: DESKTOP-GIG9OGK (i5-12450H, 32 GB RAM per OBS log)
Install payload: VetStream rundir without PDBs = 117.4 MB; stock OBS install = 548.8 MB.

| Build | Cold start (s) | Idle RAM (MB) | Lagged frames | Skipped frames |
|---|---|---|---|---|
| VetStream (stripped 33.0.1) | 3.38 | 349.7 | 2000 frames / 33.37 s (59.94 fps) | ~0 (within stop timing) |
| Stock OBS 33.0.1 | 2.02 | 619 | 1777 frames / 29.63 s (59.97 fps) | ~0 (within stop timing) |

Method: fresh process per run, time to main-window title, working set after the record window,
recording runs for 30 s (--startrecording), then OBS is closed via CloseMainWindow;
same VetStream scene collection + profile for both builds. Frame counts are
ffprobe-counted from each run's output MP4 (1920x1080 H.264 NVENC both runs).
Dynamic game content will stress the encoder harder than
the template scenes used here; treat frame numbers as a pipeline sanity gate, not a
worst-case gaming benchmark.

Notes: VetStream ran first (cold caches); treat its cold-start time as pessimistic.
RAM is the clear win in this pass (350 MB vs 619 MB working set).
