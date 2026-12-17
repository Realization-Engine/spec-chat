using System.Text.Json;
using TodoApp.Domain;

namespace TodoApp.Persistence;

public sealed class JsonTodoRepository(string path = "todos.json") : ITodoRepository
{
    private readonly string file = Path.GetFullPath(path);
    private static readonly JsonSerializerOptions Options = new()
    {
        RespectRequiredConstructorParameters = true,
        WriteIndented = true
    };

    public TodoState Load()
    {
        TodoState? state;
        try
        {
            using var stream = File.OpenRead(file);
            state = JsonSerializer.Deserialize<TodoState>(stream, Options);
        }
        catch (FileNotFoundException)
        {
            var empty = new TodoState(0, []);
            Write(empty, overwrite: false);
            return empty;
        }

        var ids = new HashSet<int>();
        if (state?.Items is null || state.LastId < 0 ||
            state.Items.Any(i => i is null || i.Id <= 0 || i.Id > state.LastId ||
                !ids.Add(i.Id) || string.IsNullOrWhiteSpace(i.Title)))
            throw new InvalidDataException($"Invalid todo list in '{file}'.");
        return state;
    }

    public void Save(TodoState state) => Write(state, overwrite: true);

    private void Write(TodoState state, bool overwrite)
    {
        var temp = $"{file}.{Guid.NewGuid():N}.tmp";
        try
        {
            using (var stream = File.Open(temp, FileMode.CreateNew, FileAccess.Write))
                JsonSerializer.Serialize(stream, state, Options);
            File.Move(temp, file, overwrite);
        }
        finally
        {
            File.Delete(temp);
        }
    }
}
