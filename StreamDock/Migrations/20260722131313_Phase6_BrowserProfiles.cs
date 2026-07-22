using System;
using Microsoft.EntityFrameworkCore.Migrations;

#nullable disable

namespace StreamDock.Migrations
{
    /// <inheritdoc />
    public partial class Phase6_BrowserProfiles : Migration
    {
        /// <inheritdoc />
        protected override void Up(MigrationBuilder migrationBuilder)
        {
            migrationBuilder.DropForeignKey(
                name: "FK_BrowserProfiles_Applications_ApplicationId",
                table: "BrowserProfiles");

            migrationBuilder.AddColumn<Guid>(
                name: "BrowserProfileId",
                table: "Applications",
                type: "TEXT",
                nullable: true);

            migrationBuilder.Sql("UPDATE Applications SET BrowserProfileId = (SELECT Id FROM BrowserProfiles WHERE BrowserProfiles.ApplicationId = Applications.Id LIMIT 1) WHERE EXISTS (SELECT 1 FROM BrowserProfiles WHERE BrowserProfiles.ApplicationId = Applications.Id);");

            migrationBuilder.DropIndex(
                name: "IX_BrowserProfiles_ApplicationId",
                table: "BrowserProfiles");

            migrationBuilder.DropColumn(
                name: "ApplicationId",
                table: "BrowserProfiles");

            migrationBuilder.AddColumn<string>(
                name: "Name",
                table: "BrowserProfiles",
                type: "TEXT",
                maxLength: 255,
                nullable: false,
                defaultValue: "");

            migrationBuilder.Sql("UPDATE BrowserProfiles SET Name = 'Profile ' || substr(Id, 1, 8) WHERE Name = '';");

            migrationBuilder.CreateIndex(
                name: "IX_BrowserProfiles_Name",
                table: "BrowserProfiles",
                column: "Name",
                unique: true);

            migrationBuilder.CreateIndex(
                name: "IX_Applications_BrowserProfileId",
                table: "Applications",
                column: "BrowserProfileId");

            migrationBuilder.AddForeignKey(
                name: "FK_Applications_BrowserProfiles_BrowserProfileId",
                table: "Applications",
                column: "BrowserProfileId",
                principalTable: "BrowserProfiles",
                principalColumn: "Id",
                onDelete: ReferentialAction.SetNull);
        }

        /// <inheritdoc />
        protected override void Down(MigrationBuilder migrationBuilder)
        {
            migrationBuilder.DropForeignKey(
                name: "FK_Applications_BrowserProfiles_BrowserProfileId",
                table: "Applications");

            migrationBuilder.DropIndex(
                name: "IX_BrowserProfiles_Name",
                table: "BrowserProfiles");

            migrationBuilder.DropIndex(
                name: "IX_Applications_BrowserProfileId",
                table: "Applications");

            migrationBuilder.DropColumn(
                name: "Name",
                table: "BrowserProfiles");

            migrationBuilder.AddColumn<Guid>(
                name: "ApplicationId",
                table: "BrowserProfiles",
                type: "TEXT",
                nullable: false,
                defaultValue: new Guid("00000000-0000-0000-0000-000000000000"));

            migrationBuilder.Sql("UPDATE BrowserProfiles SET ApplicationId = (SELECT Id FROM Applications WHERE Applications.BrowserProfileId = BrowserProfiles.Id LIMIT 1) WHERE EXISTS (SELECT 1 FROM Applications WHERE Applications.BrowserProfileId = BrowserProfiles.Id);");

            migrationBuilder.DropColumn(
                name: "BrowserProfileId",
                table: "Applications");

            migrationBuilder.CreateIndex(
                name: "IX_BrowserProfiles_ApplicationId",
                table: "BrowserProfiles",
                column: "ApplicationId",
                unique: true);

            migrationBuilder.AddForeignKey(
                name: "FK_BrowserProfiles_Applications_ApplicationId",
                table: "BrowserProfiles",
                column: "ApplicationId",
                principalTable: "Applications",
                principalColumn: "Id",
                onDelete: ReferentialAction.Cascade);
        }
    }
}
