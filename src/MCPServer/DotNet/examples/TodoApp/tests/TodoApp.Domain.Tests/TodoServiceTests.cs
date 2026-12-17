using Xunit;

namespace TodoApp.Domain.Tests;

public sealed class TodoServiceTests
{
    private sealed class Store : ITodoRepository
    {
        private TodoState state = new(0, []);
        public TodoState Load() => state;
        public void Save(TodoState next) => state = next;
    }

    [Fact]
    public void AddItem_EmptyTitle_RejectsWithoutConsumingId()
    {
        var service = new TodoService(new Store());
        Assert.Throws<ArgumentException>(() => service.AddItem("  "));
        Assert.Equal(new TodoItem(1, "First", false), service.AddItem("First"));
    }

    [Fact]
    public void AddItem_DeletedLastItemAndReloaded_DoesNotReuseId()
    {
        var store = new Store();
        var service = new TodoService(store);
        var item = service.AddItem("First");
        Assert.True(service.DeleteItem(item.Id));
        var reopened = new TodoService(store);
        Assert.Empty(reopened.ListItems());
        Assert.Equal(2, reopened.AddItem("Second").Id);
    }

    [Fact]
    public void CompleteItem_ExistingId_PersistsOnlySelectedChange()
    {
        var store = new Store();
        var service = new TodoService(store);
        var first = service.AddItem("First");
        var second = service.AddItem("Second");
        Assert.True(service.CompleteItem(second.Id));
        Assert.False(service.CompleteItem(99));
        Assert.False(service.DeleteItem(99));
        Assert.Equal([first, second with { IsCompleted = true }], new TodoService(store).ListItems());
    }
}
