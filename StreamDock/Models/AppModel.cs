using System;

namespace StreamDock.Models
{
    public class AppModel
    {
        public Guid Id { get; set; }
        public string DisplayName { get; set; } = string.Empty;
        public string OriginalUrl { get; set; } = string.Empty;
        public string ResolvedUrl { get; set; } = string.Empty;
        public string Description { get; set; } = string.Empty;
        public string CoverImagePath { get; set; } = string.Empty;
        public string IconPath { get; set; } = string.Empty;
        public string AccentColorHex { get; set; } = string.Empty;
        public Guid? BrowserProfileId { get; set; }
        public BrowserProfileModel? BrowserProfile { get; set; }
        public Guid? FolderId { get; set; }
        public FolderModel? Folder { get; set; }
        
        public int? PinnedOrderIndex { get; set; }
        public int OrderIndex { get; set; }
        
        // TODO: Deprecated. Keep SortOrder temporarily to ensure backwards compatibility 
        // during Phase 1 data migration. OrderIndex is the long-term replacement. 
        // Remove this property after the migration to OrderIndex is fully completed.
        public int SortOrder { get; set; }
        public DateTime CreatedDate { get; set; }
        public DateTime ModifiedDate { get; set; }
        public int LaunchCount { get; set; }
        public DateTime? LastLaunched { get; set; }
        
        public bool IsFavorite { get; set; }
        public bool IsPinned { get; set; }
        public bool IsDeleted { get; set; }
        
        public bool IsCustomIcon { get; set; }
        public bool IsCustomCover { get; set; }
        public bool IsCustomAccentColor { get; set; }
        
        public DateTime? LastMetadataRefresh { get; set; }
        public DateTime? LastArtworkRefresh { get; set; }

        [System.ComponentModel.DataAnnotations.Schema.NotMapped]
        public string AbsoluteIconPath { get; set; } = string.Empty;

        [System.ComponentModel.DataAnnotations.Schema.NotMapped]
        public string AbsoluteCoverPath { get; set; } = string.Empty;
    }
}
