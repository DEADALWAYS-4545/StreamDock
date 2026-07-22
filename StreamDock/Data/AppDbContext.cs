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
        public DbSet<FolderModel> Folders { get; set; }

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
                optionsBuilder.UseSqlite($"Data Source={GetDatabasePath()}");
            }
        }

        public static string GetDatabasePath()
        {
            string localAppData = Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData);
            string dbDirectory = Path.Combine(localAppData, "StreamDock", "Database");
            if (!Directory.Exists(dbDirectory))
            {
                Directory.CreateDirectory(dbDirectory);
            }
            return Path.Combine(dbDirectory, "streamdock.db");
        }

        protected override void OnModelCreating(ModelBuilder modelBuilder)
        {
            base.OnModelCreating(modelBuilder);

            // Configure FolderModel
            modelBuilder.Entity<FolderModel>(entity =>
            {
                entity.HasKey(e => e.Id);
                entity.Property(e => e.Name).IsRequired().HasMaxLength(255);
                entity.HasIndex(e => e.OrderIndex);
            });

            // Configure AppModel
            modelBuilder.Entity<AppModel>(entity =>
            {
                entity.HasKey(e => e.Id);
                
                // Property constraints
                entity.Property(e => e.DisplayName).HasMaxLength(255);
                entity.Property(e => e.OriginalUrl).HasMaxLength(2048);
                entity.Property(e => e.ResolvedUrl).HasMaxLength(2048);
                entity.Property(e => e.Description).HasMaxLength(1000);
                entity.Property(e => e.CoverImagePath).HasMaxLength(500);
                entity.Property(e => e.IconPath).HasMaxLength(500);
                entity.Property(e => e.AccentColorHex).HasMaxLength(7);

                // Default values
                entity.Property(e => e.OrderIndex).HasDefaultValue(0);
                entity.Property(e => e.LaunchCount).HasDefaultValue(0);
                entity.Property(e => e.IsFavorite).HasDefaultValue(false);
                entity.Property(e => e.IsPinned).HasDefaultValue(false);
                entity.Property(e => e.IsDeleted).HasDefaultValue(false);
                entity.Property(e => e.IsCustomIcon).HasDefaultValue(false);
                entity.Property(e => e.IsCustomCover).HasDefaultValue(false);
                entity.Property(e => e.IsCustomAccentColor).HasDefaultValue(false);
                
                // Add non-unique indexes for fast searching and sorting
                entity.HasIndex(e => e.DisplayName);
                entity.HasIndex(e => e.OriginalUrl);
                entity.HasIndex(e => e.ResolvedUrl);
                entity.HasIndex(e => e.SortOrder);
                entity.HasIndex(e => e.OrderIndex);
                entity.HasIndex(e => e.PinnedOrderIndex);
                entity.HasIndex(e => e.LastLaunched);
                entity.HasIndex(e => new { e.FolderId, e.OrderIndex });
                
                // Many Apps to One Folder
                entity.HasOne(e => e.Folder)
                      .WithMany(f => f.Apps)
                      .HasForeignKey(e => e.FolderId)
                      .OnDelete(DeleteBehavior.SetNull);

                // Many Apps to One BrowserProfile
                entity.HasOne(e => e.BrowserProfile)
                      .WithMany(b => b.Applications)
                      .HasForeignKey(e => e.BrowserProfileId)
                      .OnDelete(DeleteBehavior.SetNull);
            });

            // Configure BrowserProfileModel
            modelBuilder.Entity<BrowserProfileModel>(entity =>
            {
                entity.HasKey(e => e.Id);
                entity.Property(e => e.Name).IsRequired().HasMaxLength(255);
                entity.HasIndex(e => e.Name).IsUnique();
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
