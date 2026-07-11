using Microsoft.EntityFrameworkCore;
using StreamDock.Models;
using System.IO;

namespace StreamDock.Data
{
    public class AppDbContext : DbContext
    {
        public DbSet<AppModel> Applications { get; set; }
        public DbSet<BrowserProfileModel> BrowserProfiles { get; set; }
        public DbSet<MetadataCacheModel> MetadataCache { get; set; }
        public DbSet<SettingModel> Settings { get; set; }

        public AppDbContext()
        {
        }

        public AppDbContext(DbContextOptions<AppDbContext> options) : base(options)
        {
        }

        protected override void OnConfiguring(DbContextOptionsBuilder optionsBuilder)
        {
            if (!optionsBuilder.IsConfigured)
            {
                string localAppData = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
                string dbDirectory = Path.Combine(localAppData, "StreamDock", "Database");
                if (!Directory.Exists(dbDirectory))
                {
                    Directory.CreateDirectory(dbDirectory);
                }
                string dbPath = Path.Combine(dbDirectory, "streamdock.db");
                optionsBuilder.UseSqlite($"Data Source={dbPath}");
            }
        }

        protected override void OnModelCreating(ModelBuilder modelBuilder)
        {
            base.OnModelCreating(modelBuilder);

            // Configure AppModel
            modelBuilder.Entity<AppModel>(entity =>
            {
                entity.HasKey(e => e.Id);
                
                // Add non-unique indexes for fast searching and sorting
                entity.HasIndex(e => e.DisplayName);
                entity.HasIndex(e => e.OriginalUrl);
                entity.HasIndex(e => e.ResolvedUrl);
                entity.HasIndex(e => e.SortOrder);
                
                // One App has One BrowserProfile
                entity.HasOne(e => e.BrowserProfile)
                      .WithOne(b => b.Application)
                      .HasForeignKey<BrowserProfileModel>(b => b.ApplicationId)
                      .OnDelete(DeleteBehavior.Cascade);
            });

            // Configure BrowserProfileModel
            modelBuilder.Entity<BrowserProfileModel>(entity =>
            {
                entity.HasKey(e => e.Id);
            });

            // Configure MetadataCacheModel
            modelBuilder.Entity<MetadataCacheModel>(entity =>
            {
                entity.HasKey(e => e.Id);
                
                // One App has One MetadataCache
                entity.HasOne(e => e.Application)
                      .WithOne()
                      .HasForeignKey<MetadataCacheModel>(m => m.ApplicationId)
                      .OnDelete(DeleteBehavior.Cascade);
            });

            // Configure SettingModel
            modelBuilder.Entity<SettingModel>(entity =>
            {
                entity.HasKey(e => e.Id);
                entity.HasIndex(e => new { e.Category, e.Key }).IsUnique();
            });
        }
    }
}
