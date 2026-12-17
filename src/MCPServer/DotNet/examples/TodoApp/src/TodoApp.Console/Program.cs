using System.Text.Json;
using TodoApp.Domain;
using TodoApp.Persistence;

if (args.Length > 1 || (args.Length == 1 && string.IsNullOrWhiteSpace(args[0])))
{
    Console.Error.WriteLine("Usage: TodoApp.Console [json-file]");
    return 2;
}

try
{
    var todos = new TodoService(new JsonTodoRepository(args.FirstOrDefault() ?? "todos.json"));
    while (true)
    {
        Console.WriteLine("\n1. Add item\n2. Complete item\n3. Delete item\n4. List items\n5. Quit");
        Console.Write("Choose 1-5: ");
        var choice = Console.ReadLine();
        switch (choice)
        {
            case "1":
                Console.Write("Title: ");
                var title = Console.ReadLine();
                if (title is null) return 0;
                if (string.IsNullOrWhiteSpace(title))
                    Console.WriteLine("Enter a non-empty title.");
                else
                    Console.WriteLine($"Added item {todos.AddItem(title).Id}.");
                break;
            case "2":
            case "3":
                Console.Write("Item ID: ");
                var input = Console.ReadLine();
                if (input is null) return 0;
                if (!int.TryParse(input, out var id) || id <= 0)
                {
                    Console.WriteLine("Enter a positive integer.");
                    break;
                }
                var found = choice == "2" ? todos.CompleteItem(id) : todos.DeleteItem(id);
                Console.WriteLine(!found ? "Item not found." : choice == "2" ? "Item completed." : "Item deleted.");
                break;
            case "4":
                var items = todos.ListItems();
                if (items.Count == 0) Console.WriteLine("No items yet.");
                foreach (var item in items)
                    Console.WriteLine($"{item.Id}. [{(item.IsCompleted ? 'X' : ' ')}] {item.Title}");
                break;
            case "5":
            case null:
                return 0;
            default:
                Console.WriteLine("Choose a number from 1 to 5.");
                break;
        }
    }
}
catch (Exception error) when (error is IOException or InvalidDataException or UnauthorizedAccessException
    or JsonException or ArgumentException or NotSupportedException or OverflowException)
{
    Console.Error.WriteLine($"TodoApp: {error.Message}");
    return 1;
}
