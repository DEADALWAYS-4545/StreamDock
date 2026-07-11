using System;
using System.Collections.ObjectModel;
using System.Threading.Tasks;
using CommunityToolkit.Mvvm.ComponentModel;
using CommunityToolkit.Mvvm.Input;
using StreamDock.Models;
using StreamDock.Repositories;
using StreamDock.Services;

namespace StreamDock.ViewModels
{
    public partial class HomeViewModel : ObservableObject
    {
        private readonly IAppRepository _appRepository;
        private readonly IImageCacheService _imageCacheService;

        [ObservableProperty]
        private bool _isEmptyState = true;

        public ObservableCollection<AppModel> Applications { get; } = new();

        public HomeViewModel(IAppRepository appRepository, IImageCacheService imageCacheService)
        {
            _appRepository = appRepository;
            _imageCacheService = imageCacheService;
        }

        [RelayCommand]
        public async Task LoadApplicationsAsync()
        {
            Applications.Clear();
            var apps = await _appRepository.GetAllAsync(includeDeleted: false);
            foreach (var app in apps)
            {
                if (!string.IsNullOrWhiteSpace(app.IconPath))
                {
                    app.AbsoluteIconPath = _imageCacheService.GetAbsoluteCachePath(app.IconPath);
                }
                if (!string.IsNullOrWhiteSpace(app.CoverImagePath))
                {
                    app.AbsoluteCoverPath = _imageCacheService.GetAbsoluteCachePath(app.CoverImagePath);
                }
                Applications.Add(app);
            }
            IsEmptyState = Applications.Count == 0;
        }

        [RelayCommand]
        public async Task DeleteApplicationAsync(Guid appId)
        {
            await _appRepository.SoftDeleteAsync(appId);
            await LoadApplicationsAsync();
        }
    }
}
