using System;
using Microsoft.EntityFrameworkCore.Migrations;

#nullable disable

namespace StreamDock.Migrations
{
    /// <inheritdoc />
    public partial class Phase1_DatabaseFoundation : Migration
    {
        /// <inheritdoc />
        protected override void Up(MigrationBuilder migrationBuilder)
        {
            migrationBuilder.AddColumn<Guid>(
                name: "FolderId",
                table: "Applications",
                type: "TEXT",
                nullable: true);

            migrationBuilder.AddColumn<int>(
                name: "OrderIndex",
                table: "Applications",
                type: "INTEGER",
                nullable: false,
                defaultValue: 0);

            migrationBuilder.AddColumn<int>(
                name: "PinnedOrderIndex",
                table: "Applications",
                type: "INTEGER",
                nullable: true);

            migrationBuilder.CreateTable(
                name: "Folders",
                columns: table => new
                {
                    Id = table.Column<Guid>(type: "TEXT", nullable: false),
                    Name = table.Column<string>(type: "TEXT", maxLength: 255, nullable: false),
                    OrderIndex = table.Column<int>(type: "INTEGER", nullable: false),
                    CreatedDate = table.Column<DateTime>(type: "TEXT", nullable: false),
                    ModifiedDate = table.Column<DateTime>(type: "TEXT", nullable: false)
                },
                constraints: table =>
                {
                    table.PrimaryKey("PK_Folders", x => x.Id);
                });

            migrationBuilder.CreateIndex(
                name: "IX_Applications_FolderId_OrderIndex",
                table: "Applications",
                columns: new[] { "FolderId", "OrderIndex" });

            migrationBuilder.CreateIndex(
                name: "IX_Applications_LastLaunched",
                table: "Applications",
                column: "LastLaunched");

            migrationBuilder.CreateIndex(
                name: "IX_Applications_OrderIndex",
                table: "Applications",
                column: "OrderIndex");

            migrationBuilder.CreateIndex(
                name: "IX_Applications_PinnedOrderIndex",
                table: "Applications",
                column: "PinnedOrderIndex");

            migrationBuilder.CreateIndex(
                name: "IX_Folders_OrderIndex",
                table: "Folders",
                column: "OrderIndex");

            migrationBuilder.AddForeignKey(
                name: "FK_Applications_Folders_FolderId",
                table: "Applications",
                column: "FolderId",
                principalTable: "Folders",
                principalColumn: "Id",
                onDelete: ReferentialAction.SetNull);
        }

        /// <inheritdoc />
        protected override void Down(MigrationBuilder migrationBuilder)
        {
            migrationBuilder.DropForeignKey(
                name: "FK_Applications_Folders_FolderId",
                table: "Applications");

            migrationBuilder.DropTable(
                name: "Folders");

            migrationBuilder.DropIndex(
                name: "IX_Applications_FolderId_OrderIndex",
                table: "Applications");

            migrationBuilder.DropIndex(
                name: "IX_Applications_LastLaunched",
                table: "Applications");

            migrationBuilder.DropIndex(
                name: "IX_Applications_OrderIndex",
                table: "Applications");

            migrationBuilder.DropIndex(
                name: "IX_Applications_PinnedOrderIndex",
                table: "Applications");

            migrationBuilder.DropColumn(
                name: "FolderId",
                table: "Applications");

            migrationBuilder.DropColumn(
                name: "OrderIndex",
                table: "Applications");

            migrationBuilder.DropColumn(
                name: "PinnedOrderIndex",
                table: "Applications");
        }
    }
}
