using System;
using System.Collections.Generic;
using System.IO;
using System.Threading;
using System.Threading.Tasks;
using StreamDock.Models;
using StreamDock.Repositories;

namespace StreamDock.Services
{
    public class BrowserProfileService : IBrowserProfileService
    {
        private readonly IBrowserProfileRepository _profileRepository;
        private readonly IAppRepository _appRepository;
        private readonly string _profilesDirectory;

        public BrowserProfileService(IBrowserProfileRepository profileRepository, IAppRepository appRepository)
        {
            _profileRepository = profileRepository;
            _appRepository = appRepository;
            _profilesDirectory = Path.Combine(
                Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData),
                "StreamDock", "Profiles");
                
            if (!Directory.Exists(_profilesDirectory))
            {
                Directory.CreateDirectory(_profilesDirectory);
            }
        }

        public async Task<IReadOnlyList<BrowserProfileModel>> GetAllProfilesAsync(CancellationToken cancellationToken = default)
        {
            return await _profileRepository.GetAllAsync(cancellationToken);
        }

        public async Task<BrowserProfileModel> GetOrCreateDefaultProfileAsync(CancellationToken cancellationToken = default)
        {
            var defaultProfile = await _profileRepository.GetDefaultProfileAsync(cancellationToken);
            if (defaultProfile != null)
                return defaultProfile;

            var profileId = Guid.NewGuid();
            var profile = new BrowserProfileModel
            {
                Id = profileId,
                Name = "Default",
                ProfilePath = profileId.ToString(),
                CreatedDate = DateTime.UtcNow,
                ModifiedDate = DateTime.UtcNow,
                IsDefault = true
            };

            await _profileRepository.AddAsync(profile, cancellationToken);
            
            var path = GetProfileDirectoryPath(profile.ProfilePath);
            if (!Directory.Exists(path))
            {
                Directory.CreateDirectory(path);
            }

            return profile;
        }

        public async Task<BrowserProfileModel> CreateProfileAsync(string name, CancellationToken cancellationToken = default)
        {
            if (string.IsNullOrWhiteSpace(name))
                throw new ArgumentException("Profile name cannot be empty.", nameof(name));

            var existing = await _profileRepository.GetByNameAsync(name, cancellationToken);
            if (existing != null)
                throw new InvalidOperationException($"A profile named '{name}' already exists.");

            var profileId = Guid.NewGuid();
            var profile = new BrowserProfileModel
            {
                Id = profileId,
                Name = name,
                ProfilePath = profileId.ToString(),
                CreatedDate = DateTime.UtcNow,
                ModifiedDate = DateTime.UtcNow,
                IsDefault = false
            };

            await _profileRepository.AddAsync(profile, cancellationToken);
            
            // Create the directory
            var path = GetProfileDirectoryPath(profile.ProfilePath);
            if (!Directory.Exists(path))
            {
                Directory.CreateDirectory(path);
            }

            return profile;
        }

        public async Task RenameProfileAsync(Guid profileId, string newName, CancellationToken cancellationToken = default)
        {
            if (string.IsNullOrWhiteSpace(newName))
                throw new ArgumentException("Profile name cannot be empty.", nameof(newName));

            var profile = await _profileRepository.GetByIdAsync(profileId, cancellationToken)
                ?? throw new InvalidOperationException("Profile not found.");

            if (profile.Name.Equals(newName, StringComparison.OrdinalIgnoreCase))
                return;

            var existing = await _profileRepository.GetByNameAsync(newName, cancellationToken);
            if (existing != null && existing.Id != profileId)
                throw new InvalidOperationException($"A profile named '{newName}' already exists.");

            profile.Name = newName;
            profile.ModifiedDate = DateTime.UtcNow;

            await _profileRepository.UpdateAsync(profile, cancellationToken);
        }

        public async Task<BrowserProfileModel> DuplicateProfileAsync(Guid sourceProfileId, string newName, CancellationToken cancellationToken = default)
        {
            if (string.IsNullOrWhiteSpace(newName))
                throw new ArgumentException("Profile name cannot be empty.", nameof(newName));

            var sourceProfile = await _profileRepository.GetByIdAsync(sourceProfileId, cancellationToken)
                ?? throw new InvalidOperationException("Source profile not found.");

            var existing = await _profileRepository.GetByNameAsync(newName, cancellationToken);
            if (existing != null)
                throw new InvalidOperationException($"A profile named '{newName}' already exists.");

            var newProfileId = Guid.NewGuid();
            var newProfile = new BrowserProfileModel
            {
                Id = newProfileId,
                Name = newName,
                ProfilePath = newProfileId.ToString(),
                CreatedDate = DateTime.UtcNow,
                ModifiedDate = DateTime.UtcNow,
                IsDefault = false,
                StorageUsage = sourceProfile.StorageUsage
            };

            await _profileRepository.AddAsync(newProfile, cancellationToken);

            var sourceDir = GetProfileDirectoryPath(sourceProfile.ProfilePath);
            var destDir = GetProfileDirectoryPath(newProfile.ProfilePath);

            if (Directory.Exists(sourceDir))
            {
                CopyDirectory(sourceDir, destDir);
            }
            else
            {
                Directory.CreateDirectory(destDir);
            }

            return newProfile;
        }

        public async Task DeleteProfileAsync(Guid profileId, bool deleteDataFolder, CancellationToken cancellationToken = default)
        {
            var profile = await _profileRepository.GetByIdAsync(profileId, cancellationToken)
                ?? throw new InvalidOperationException("Profile not found.");

            if (profile.IsDefault)
                throw new InvalidOperationException("Cannot delete the default profile.");

            var linkedCount = await _profileRepository.GetLinkedAppCountAsync(profileId, cancellationToken);
            if (linkedCount > 0)
                throw new InvalidOperationException($"Cannot delete profile because it is assigned to {linkedCount} applications.");

            await _profileRepository.DeleteAsync(profileId, cancellationToken);

            if (deleteDataFolder)
            {
                var dir = GetProfileDirectoryPath(profile.ProfilePath);
                if (Directory.Exists(dir))
                {
                    try { Directory.Delete(dir, true); } catch { }
                }
            }
        }

        public async Task AssignProfileToAppAsync(Guid appId, Guid profileId, CancellationToken cancellationToken = default)
        {
            var profile = await _profileRepository.GetByIdAsync(profileId, cancellationToken)
                ?? throw new InvalidOperationException("Profile not found.");
                
            var app = await _appRepository.GetByIdAsync(appId, cancellationToken)
                ?? throw new InvalidOperationException("Application not found.");

            app.BrowserProfileId = profileId;
            app.ModifiedDate = DateTime.UtcNow;
            
            await _appRepository.UpdateAsync(app, cancellationToken);
        }

        public async Task<int> GetLinkedAppCountAsync(Guid profileId, CancellationToken cancellationToken = default)
        {
            return await _profileRepository.GetLinkedAppCountAsync(profileId, cancellationToken);
        }

        public string GetProfileDirectoryPath(string profilePath)
        {
            return Path.Combine(_profilesDirectory, profilePath);
        }

        private void CopyDirectory(string sourceDir, string destinationDir)
        {
            var dir = new DirectoryInfo(sourceDir);

            if (!dir.Exists)
                return;

            Directory.CreateDirectory(destinationDir);

            foreach (var file in dir.GetFiles())
            {
                string targetFilePath = Path.Combine(destinationDir, file.Name);
                file.CopyTo(targetFilePath);
            }

            foreach (var subDir in dir.GetDirectories())
            {
                string newDestinationDir = Path.Combine(destinationDir, subDir.Name);
                CopyDirectory(subDir.FullName, newDestinationDir);
            }
        }
    }
}
