using System;
using System.Collections.Generic;

namespace StreamDock.Models
{
    public class FolderModel
    {
        public Guid Id { get; set; }
        public string Name { get; set; } = string.Empty;
        public int OrderIndex { get; set; }
        
        public DateTime CreatedDate { get; set; }
        public DateTime ModifiedDate { get; set; }

        public ICollection<AppModel> Apps { get; set; } = new List<AppModel>();
    }
}
