# Windows: recipes run under Git for Windows' bash and coreutils (usr/bin), so
# `just` works from PowerShell or cmd without mise. Elsewhere PATH is unchanged.
export PATH := if os_family() == "windows" { env("ProgramFiles") / "Git/usr/bin;" + env("PATH") } else { env("PATH") }
