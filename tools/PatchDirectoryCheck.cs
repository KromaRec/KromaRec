// Compile beside the unmodified Patch 0.7.6 Origin, ClientSettings and ServiceDirectory.
using System;
using System.IO;
using System.Text.Json;
using RecNetPlugin;

int origins = 0, routes = 0;
foreach (var path in args)
{
    var file = Path.GetFileName(path);
    var bytes = File.ReadAllBytes(path);
    var local = file.Contains("local-http");
    var ns = file.EndsWith("-3.json") ? "start" : "ns";
    using var json = JsonDocument.Parse(bytes);
    var api = new Uri(json.RootElement.GetProperty("API").GetString());
    var port = local ? api.Port : int.Parse(file.Split('-')[3]);
    var discovery = new Uri(local ? $"http://{ns}.rec.test:{port}" : $"https://{ns}.rec.example.com:{port}");
    var settings = new ClientSettings(discovery, "192.168.1.219", 5058, "eu", "fixture");
    var dir = ServiceDirectory.ReadBytes(bytes, settings);
    if (dir == null || dir.Api != api || dir.ServiceCount != (file.StartsWith("minimal-") ? 33 : 36))
        throw new Exception(file);
    origins += dir.ServiceCount;
    foreach (var route in ServiceDirectory.Startup)
    {
        if (new Uri(dir.Api, route).AbsoluteUri != api.GetLeftPart(UriPartial.Authority) + route)
            throw new Exception(file);
        routes++;
    }
    var wrong = settings with { Discovery = new UriBuilder(discovery) { Port = port == 443 ? 8443 : 443 }.Uri };
    if (ServiceDirectory.ReadBytes(bytes, wrong) != null) throw new Exception("port mismatch accepted");
}
if (args.Length != 7) throw new Exception("Use a fresh discovery fixture directory");
Console.WriteLine($"PASS {origins} origin values, {routes} URLs, {args.Length} port rejections");
