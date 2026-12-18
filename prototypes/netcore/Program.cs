using System.Text;

Console.OutputEncoding = Encoding.UTF8;

const int Width = 20;
const int Height = 20;
const int TickMs = 120;

const string Head = "\x1b[92m██\x1b[0m";
const string Body = "\x1b[32m██\x1b[0m";
const string FoodCell = "\x1b[91m██\x1b[0m";
const string Empty = "  ";
const string Dim = "\x1b[90m";
const string AnsiReset = "\x1b[0m";

var snake = new LinkedList<(int x, int y)>();
var dir = (x: 1, y: 0);
var nextDir = dir;
var food = (x: 0, y: 0);
var rng = new Random();
var score = 0;
var gameOver = false;
var paused = false;
var running = true;

Reset();

Console.CursorVisible = false;
Console.Clear();

try
{
    while (running)
    {
        ProcessInput();
        if (!paused && !gameOver)
        {
            Tick();
        }
        Draw();
        Thread.Sleep(TickMs);
    }
}
finally
{
    Console.CursorVisible = true;
    Console.ResetColor();
    Console.Clear();
}

void ProcessInput()
{
    while (Console.KeyAvailable)
    {
        switch (Console.ReadKey(true).Key)
        {
            case ConsoleKey.UpArrow:
            case ConsoleKey.W: TryTurn((0, -1)); break;
            case ConsoleKey.DownArrow:
            case ConsoleKey.S: TryTurn((0, 1)); break;
            case ConsoleKey.LeftArrow:
            case ConsoleKey.A: TryTurn((-1, 0)); break;
            case ConsoleKey.RightArrow:
            case ConsoleKey.D: TryTurn((1, 0)); break;
            case ConsoleKey.Spacebar: paused = !paused; break;
            case ConsoleKey.Enter when gameOver: Reset(); break;
            case ConsoleKey.Q: running = false; break;
        }
    }
}

void TryTurn((int x, int y) d)
{
    if (d.x == -dir.x && d.y == -dir.y)
    {
        return; // no 180-degree reversal
    }
    nextDir = d;
}

void Tick()
{
    dir = nextDir;
    var head = snake.First!.Value;
    var newHead = (x: head.x + dir.x, y: head.y + dir.y);
    if (newHead.x < 0 || newHead.x >= Width || newHead.y < 0 || newHead.y >= Height)
    {
        gameOver = true;
        return;
    }
    var eats = newHead == food;
    if (!eats)
    {
        snake.RemoveLast(); // tail vacates before self-collision check
    }
    if (snake.Contains(newHead))
    {
        gameOver = true;
        return;
    }
    snake.AddFirst(newHead);
    if (eats)
    {
        score++;
        PlaceFood();
    }
}

void PlaceFood()
{
    do
    {
        food = (rng.Next(Width), rng.Next(Height));
    } while (snake.Contains(food));
}

void Reset()
{
    snake.Clear();
    snake.AddFirst((9, 10));
    snake.AddLast((8, 10));
    snake.AddLast((7, 10));
    dir = (1, 0);
    nextDir = dir;
    score = 0;
    gameOver = false;
    paused = false;
    PlaceFood();
}

void Draw()
{
    var sb = new StringBuilder();
    sb.Append(Dim).Append('┌').Append(new string('─', Width * 2)).Append("┐").Append(AnsiReset).Append('\n');

    var occupied = new bool[Width, Height];
    foreach (var s in snake)
    {
        occupied[s.x, s.y] = true;
    }

    var headCell = snake.First!.Value;
    for (var y = 0; y < Height; y++)
    {
        sb.Append(Dim).Append('│').Append(AnsiReset);
        for (var x = 0; x < Width; x++)
        {
            if ((x, y) == headCell)
            {
                sb.Append(Head);
            }
            else if (occupied[x, y])
            {
                sb.Append(Body);
            }
            else if ((x, y) == food)
            {
                sb.Append(FoodCell);
            }
            else
            {
                sb.Append(Empty);
            }
        }
        sb.Append(Dim).Append('│').Append(AnsiReset).Append('\n');
    }

    sb.Append(Dim).Append('└').Append(new string('─', Width * 2)).Append("┘").Append(AnsiReset).Append('\n');

    var status = gameOver ? "game over — enter to restart" : paused ? "paused" : "playing";
    sb.Append($"score {score}  ·  {status}  ·  arrows/wasd steer · space pause · q quit\n");

    Console.SetCursorPosition(0, 0);
    Console.Write(sb.ToString());
}
