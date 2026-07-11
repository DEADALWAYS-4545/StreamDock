using System;
using Microsoft.EntityFrameworkCore.Migrations;

#nullable disable

namespace StreamDock.Migrations
{
    /// <inheritdoc />
    public partial class InitialCreate : Migration
    {
        /// <inheritdoc />
        protected override void Up(MigrationBuilder migrationBuilder)
        {
            migrationBuilder.CreateTable(
                name: "Applications",
                columns: table => new
                {
                    Id = table.Column<Guid>(type: "TEXT", nullable: false),
                    DisplayName = table.Column<string>(type: "TEXT", nullable: false),
                    OriginalUrl = table.Column<string>(type: "TEXT", nullable: false),
                    ResolvedUrl = table.Column<string>(type: "TEXT", nullable: false),
                    Description = table.Column<string>(type: "TEXT", nullable: false),
                    CoverImagePath = table.Column<string>(type: "TEXT", nullable: false),
                    IconPath = table.Column<string>(type: "TEXT", nullable: false),
                    AccentColorHex = table.Column<string>(type: "TEXT", nullable: false),
                    SortOrder = table.Column<int>(type: "INTEGER", nullable: false),
                    CreatedDate = table.Column<DateTime>(type: "TEXT", nullable: false),
                    ModifiedDate = table.Column<DateTime>(type: "TEXT", nullable: false),
                    LaunchCount = table.Column<int>(type: "INTEGER", nullable: false),
                    LastLaunched = table.Column<DateTime>(type: "TEXT", nullable: true),
                    IsFavorite = table.Column<bool>(type: "INTEGER", nullable: false),
                    IsPinned = table.Column<bool>(type: "INTEGER", nullable: false),
                    IsDeleted = table.Column<bool>(type: "INTEGER", nullable: false),
                    IsCustomIcon = table.Column<bool>(type: "INTEGER", nullable: false),
                    IsCustomCover = table.Column<bool>(type: "INTEGER", nullable: false),
                    IsCustomAccentColor = table.Column<bool>(type: "INTEGER", nullable: false),
                    LastMetadataRefresh = table.Column<DateTime>(type: "TEXT", nullable: true),
                    LastArtworkRefresh = table.Column<DateTime>(type: "TEXT", nullable: true)
                },
                constraints: table =>
                {
                    table.PrimaryKey("PK_Applications", x => x.Id);
                });

            migrationBuilder.CreateTable(
                name: "Settings",
                columns: table => new
                {
                    Id = table.Column<Guid>(type: "TEXT", nullable: false),
                    Category = table.Column<string>(type: "TEXT", nullable: false),
                    Key = table.Column<string>(type: "TEXT", nullable: false),
                    Value = table.Column<string>(type: "TEXT", nullable: false),
                    ValueType = table.Column<string>(type: "TEXT", nullable: false),
                    Description = table.Column<string>(type: "TEXT", nullable: false)
                },
                constraints: table =>
                {
                    table.PrimaryKey("PK_Settings", x => x.Id);
                });

            migrationBuilder.CreateTable(
                name: "BrowserProfiles",
                columns: table => new
                {
                    Id = table.Column<Guid>(type: "TEXT", nullable: false),
                    ApplicationId = table.Column<Guid>(type: "TEXT", nullable: false),
                    ProfilePath = table.Column<string>(type: "TEXT", nullable: false),
                    CreatedDate = table.Column<DateTime>(type: "TEXT", nullable: false),
                    ModifiedDate = table.Column<DateTime>(type: "TEXT", nullable: false),
                    StorageUsage = table.Column<long>(type: "INTEGER", nullable: false),
                    IsDefault = table.Column<bool>(type: "INTEGER", nullable: false),
                    LastUsed = table.Column<DateTime>(type: "TEXT", nullable: true)
                },
                constraints: table =>
                {
                    table.PrimaryKey("PK_BrowserProfiles", x => x.Id);
                    table.ForeignKey(
                        name: "FK_BrowserProfiles_Applications_ApplicationId",
                        column: x => x.ApplicationId,
                        principalTable: "Applications",
                        principalColumn: "Id",
                        onDelete: ReferentialAction.Cascade);
                });

            migrationBuilder.CreateTable(
                name: "MetadataCache",
                columns: table => new
                {
                    Id = table.Column<Guid>(type: "TEXT", nullable: false),
                    ApplicationId = table.Column<Guid>(type: "TEXT", nullable: false),
                    DiscoveredTitle = table.Column<string>(type: "TEXT", nullable: false),
                    DiscoveredDescription = table.Column<string>(type: "TEXT", nullable: false),
                    DiscoveredCoverImagePath = table.Column<string>(type: "TEXT", nullable: false),
                    DiscoveredIconPath = table.Column<string>(type: "TEXT", nullable: false),
                    DiscoveredAccentColorHex = table.Column<string>(type: "TEXT", nullable: false),
                    DiscoveryDate = table.Column<DateTime>(type: "TEXT", nullable: false),
                    MetadataVersion = table.Column<int>(type: "INTEGER", nullable: false)
                },
                constraints: table =>
                {
                    table.PrimaryKey("PK_MetadataCache", x => x.Id);
                    table.ForeignKey(
                        name: "FK_MetadataCache_Applications_ApplicationId",
                        column: x => x.ApplicationId,
                        principalTable: "Applications",
                        principalColumn: "Id",
                        onDelete: ReferentialAction.Cascade);
                });

            migrationBuilder.CreateIndex(
                name: "IX_Applications_DisplayName",
                table: "Applications",
                column: "DisplayName");

            migrationBuilder.CreateIndex(
                name: "IX_Applications_OriginalUrl",
                table: "Applications",
                column: "OriginalUrl");

            migrationBuilder.CreateIndex(
                name: "IX_Applications_ResolvedUrl",
                table: "Applications",
                column: "ResolvedUrl");

            migrationBuilder.CreateIndex(
                name: "IX_Applications_SortOrder",
                table: "Applications",
                column: "SortOrder");

            migrationBuilder.CreateIndex(
                name: "IX_BrowserProfiles_ApplicationId",
                table: "BrowserProfiles",
                column: "ApplicationId",
                unique: true);

            migrationBuilder.CreateIndex(
                name: "IX_MetadataCache_ApplicationId",
                table: "MetadataCache",
                column: "ApplicationId",
                unique: true);

            migrationBuilder.CreateIndex(
                name: "IX_Settings_Category_Key",
                table: "Settings",
                columns: new[] { "Category", "Key" },
                unique: true);
        }

        /// <inheritdoc />
        protected override void Down(MigrationBuilder migrationBuilder)
        {
            migrationBuilder.DropTable(
                name: "BrowserProfiles");

            migrationBuilder.DropTable(
                name: "MetadataCache");

            migrationBuilder.DropTable(
                name: "Settings");

            migrationBuilder.DropTable(
                name: "Applications");
        }
    }
}
