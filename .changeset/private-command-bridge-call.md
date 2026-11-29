---
egui-pop-api: minor
egui-pop: minor
---

A private command run through the bridge (`commands.run`) no longer
leaves its arguments in clear for an agent whose grant withholds private
data: the call's `debug.call` step events (`debug.call`,
`debug.call.vetoed`) and a `debug.call.refused` are now marked
`"private": true`, as the command's own `command.dispatched` and
`command.done` are, and the `steps` collector's trace of the call is
marked too (the new `StepTrace::private`), so `host::redact_private`
redacts its arguments, result and error. Any step asked with
`"private": true` in its arguments (`steps::PRIVATE`, `steps::is_private`)
is marked the same way.
