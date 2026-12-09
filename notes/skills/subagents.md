# Sub-Agents

- **Sub-agents** - if operator has specifically requested that you use sub-agents for a task, **never** report back to operator unless the task is fully and correctly completed. If the sub-agents did not finish the work, identify remaining tasks and create new sub-agents to finish it. Monitor their work periodically (or use a second lightweight agent to) to identify cases where they try to reinvent duplicative code rather than using, extending, or refactoring existing implementations - code must **strictly** be kept DRY.
- **Sub-agent models**: Never use models provided by Anthropic (e.g., when spawning sub-agents). In Antigravity, Gemini Hydrogen or Neon are good, or in Copilot, `GPT-6.1 Sol` with short context is a good option, or `GPT-6 Luna` for lightweight work.
