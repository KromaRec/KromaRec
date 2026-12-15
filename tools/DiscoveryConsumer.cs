// Compile with the patch's actual Origin.cs in a disposable .NET 6 console project.
using System;
using System.IO;
using System.Text.Json;
using RecNetPlugin;

int count = 0;
foreach (var path in args)
{
    using var directory = JsonDocument.Parse(File.ReadAllBytes(path));
    bool local = Path.GetFileName(path).Contains("local-http");
    foreach (var service in directory.RootElement.EnumerateObject())
    {
        var origin = Origin.Parse(service.Value.GetString(), local);
        if (origin.Scheme != (local ? "http" : "https"))
            throw new Exception(service.Name);
        count++;
    }
    var api = Origin.Parse(directory.RootElement.GetProperty("API").GetString(), local);
    foreach (var route in new[] {"api/gameconfigs/v1/all", "api/config/v1/amplitude", "api/gamesight/event"})
    {
        var request = new Uri(api, route);
        if (request.AbsoluteUri != api.GetLeftPart(UriPartial.Authority) + "/" + route)
            throw new Exception(route);
    }
}
if (count == 0) throw new Exception("Supply discovery fixtures");
Console.WriteLine($"PASS {count} origin values and {args.Length * 3} absolute startup URLs");
