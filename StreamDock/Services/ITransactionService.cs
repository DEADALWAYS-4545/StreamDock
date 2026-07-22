using System;
using System.Threading;
using System.Threading.Tasks;

namespace StreamDock.Services
{
    public interface ITransactionService
    {
        Task ExecuteInTransactionAsync(Func<Task> operation, CancellationToken cancellationToken = default);
    }
}
