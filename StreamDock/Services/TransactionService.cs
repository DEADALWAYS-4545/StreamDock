using System;
using System.Threading;
using System.Threading.Tasks;
using Microsoft.EntityFrameworkCore;
using StreamDock.Data;

namespace StreamDock.Services
{
    public class TransactionService : ITransactionService
    {
        private readonly IDbContextFactory<AppDbContext> _contextFactory;
        private readonly IDbContextAccessor _accessor;

        public TransactionService(IDbContextFactory<AppDbContext> contextFactory, IDbContextAccessor accessor)
        {
            _contextFactory = contextFactory;
            _accessor = accessor;
        }

        public async Task ExecuteInTransactionAsync(Func<Task> operation, CancellationToken cancellationToken = default)
        {
            if (_accessor.AmbientContext != null)
            {
                // Already participating in an ambient transaction
                await operation();
                return;
            }

            var context = await _contextFactory.CreateDbContextAsync(cancellationToken);
            await using var contextScope = context; // Ensure disposal
            
            var transaction = await context.Database.BeginTransactionAsync(cancellationToken);
            await using var transactionScope = transaction; // Ensure disposal

            _accessor.AmbientContext = context;
            try
            {
                await operation();
                await context.SaveChangesAsync(cancellationToken);
                await transaction.CommitAsync(cancellationToken);
            }
            catch
            {
                await transaction.RollbackAsync(cancellationToken);
                throw;
            }
            finally
            {
                _accessor.AmbientContext = null;
            }
        }
    }
}
