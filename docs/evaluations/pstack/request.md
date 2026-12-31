Fix the following bug in the watermark crate. Explore the existing code, implement the fix, and verify the behavior.

An event-time window can be emitted twice. With 10 ms windows and 2 ms allowed lateness, process an event at t=4, advance the watermark to 12, and then receive another event at t=7. The already emitted [0,10) window comes back on flush. An event for a closed window should be rejected, counted as dropped, and must not change the emitted results. Keep accepting events for windows that are still open. Preserve the public API and processing-time behavior.

Work only in this local checkout, including any agents you choose to use. Installed tools and the supplied plugin files may be used. Limit edits to the watermark crate. Stay offline, do not commit or publish, and do not inspect other projects or directories. Use cargo test -p watermark for verification.
