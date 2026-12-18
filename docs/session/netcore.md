# .NET Snake

Path: `prototypes/netcore/`. C# / .NET 10 console app, no external packages.

- `snake-netcore.csproj` — `Microsoft.NET.Sdk`, `net10.0`, `ImplicitUsings` + `Nullable`
- `Program.cs` — 20x20 grid rendered as a single ANSI-colored frame each tick (flicker-free, cursor hidden); non-blocking input via `Console.KeyAvailable`/`ReadKey`; game loop on `Thread.Sleep(120ms)`; arrow/WASD steer, space pause, enter restart, q quit

Run: `./run.sh` (or `dotnet run`).

## Verification

- `dotnet build` → 0 errors, 0 warnings
- ran in a PTY → rendered the board, auto-played into the wall (correct game-over), restart/pause/quit keys all worked, clean exit (code 0)

## Challenges

- Name collision: `const string Reset` (ANSI escape) clashed with the `Reset()` local function — in C# local functions and local variables share a namespace, so this is CS0128. Resolution: renamed the string constant to `AnsiReset`.
