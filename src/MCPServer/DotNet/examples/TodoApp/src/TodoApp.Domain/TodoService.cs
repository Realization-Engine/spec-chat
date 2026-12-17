using System;
using System.Collections.Generic;
using System.Linq;

namespace TodoApp.Domain;

public sealed record TodoItem(int Id, string Title, bool IsCompleted);

public sealed record TodoState(int LastId, IReadOnlyList<TodoItem> Items);

public interface ITodoRepository
{
    TodoState Load();
    void Save(TodoState state);
}

public sealed class TodoService(ITodoRepository repository)
{
    private TodoState state = repository.Load();

    public IReadOnlyList<TodoItem> ListItems() => state.Items;

    public TodoItem AddItem(string title)
    {
        ArgumentException.ThrowIfNullOrWhiteSpace(title);
        var item = new TodoItem(checked(state.LastId + 1), title.Trim(), false);
        Commit(new TodoState(item.Id, [.. state.Items, item]));
        return item;
    }

    public bool CompleteItem(int id)
    {
        ArgumentOutOfRangeException.ThrowIfNegativeOrZero(id);
        var item = state.Items.FirstOrDefault(i => i.Id == id);
        if (item is null) return false;
        if (!item.IsCompleted)
            Commit(state with { Items = state.Items.Select(i => i.Id == id ? i with { IsCompleted = true } : i).ToArray() });
        return true;
    }

    public bool DeleteItem(int id)
    {
        ArgumentOutOfRangeException.ThrowIfNegativeOrZero(id);
        var remaining = state.Items.Where(i => i.Id != id).ToArray();
        if (remaining.Length == state.Items.Count) return false;
        Commit(state with { Items = remaining });
        return true;
    }

    private void Commit(TodoState next)
    {
        repository.Save(next);
        state = next;
    }
}
