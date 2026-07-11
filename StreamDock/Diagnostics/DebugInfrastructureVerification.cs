using System;
using System.Threading.Tasks;
using Microsoft.EntityFrameworkCore;
using Microsoft.Extensions.DependencyInjection;
using Microsoft.Extensions.Hosting;
using StreamDock.Data;
using StreamDock.Models;
using StreamDock.Repositories;

namespace StreamDock.Diagnostics
{
    public static class DebugInfrastructureVerification
    {
        public static async Task VerifyAsync(IHost host)
        {
            Console.WriteLine("Running diagnostic infrastructure verification...");

            try
            {
                // Verify DbContextFactory resolution
                Console.WriteLine("Verifying DbContextFactory...");
                var dbContextFactory = host.Services.GetRequiredService<IDbContextFactory<AppDbContext>>();
                
                using (var context = await dbContextFactory.CreateDbContextAsync())
                {
                    Console.WriteLine("Applying pending database migrations...");
                    await context.Database.MigrateAsync();
                    Console.WriteLine("Migrations applied successfully.");
                }

                // Verify repositories resolution
                Console.WriteLine("Verifying Repository DI resolution...");
                var appRepo = host.Services.GetRequiredService<IAppRepository>();
                var profileRepo = host.Services.GetRequiredService<IBrowserProfileRepository>();
                var cacheRepo = host.Services.GetRequiredService<IMetadataCacheRepository>();
                var settingRepo = host.Services.GetRequiredService<ISettingRepository>();

                Console.WriteLine("All repositories resolved successfully!");

                // Simple Write/Read verification
                Console.WriteLine("Testing basic database operations...");
                var testSetting = new SettingModel
                {
                    Id = Guid.NewGuid(),
                    Category = "System",
                    Key = "BootVerification",
                    Value = "Passed",
                    ValueType = "String",
                    Description = "Verification setting written on startup"
                };

                await settingRepo.AddOrUpdateAsync(testSetting);
                var retrieved = await settingRepo.GetByKeyAsync("System", "BootVerification");

                if (retrieved != null && retrieved.Value == "Passed")
                {
                    Console.WriteLine($"DB Verification Succeeded. Setting Value: {retrieved.Value}");
                }
                else
                {
                    throw new Exception("Setting retrieval failed or mismatch.");
                }
            }
            catch (Exception ex)
            {
                Console.ForegroundColor = ConsoleColor.Red;
                Console.WriteLine($"Verification failed: {ex.Message}");
                Console.ResetColor();
                throw; // Rethrow to let Program.cs catch it or crash in debug
            }
        }
    }
}
