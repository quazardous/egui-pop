---
egui-pop-agent: minor
---

An application's own switch for private data now covers the agent
socket's protections too: `AgentGrantsExt::agent_private_allowed(|app|
..)` on the builder, or `grants::set_private_allowed(app, ..)` later,
gives a hook asked at each request. While it answers `true`, every agent
is treated as if its grant included private data: a command declared
`CommandSpec::private` is not refused, `inspect` is not refused for it,
and the journal, `wait` events and the `commands` collector's run history
are read unredacted. `grants::private_allowed(app)` reads the answer and
`grants::clear_private_allowed(app)` removes the hook. Without a hook
nothing changes: grants alone decide.
