#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MediaKind {
    MaintenanceRequest,
    TenantDocument,
    InspectionReminder,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MediaUpload {
    pub property_id: String,
    pub subject_id: String,
    pub kind: MediaKind,
    pub object_name: String,
    pub content_type: String,
    pub bytes: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UploadDecision {
    Multipart { part_size: usize, parts: usize },
    Direct,
}

pub fn choose_upload(upload: &MediaUpload) -> UploadDecision {
    const PART_SIZE: usize = 8 * 1024 * 1024;
    if upload.bytes > PART_SIZE {
        UploadDecision::Multipart {
            part_size: PART_SIZE,
            parts: (upload.bytes + PART_SIZE - 1) / PART_SIZE,
        }
    } else {
        UploadDecision::Direct
    }
}

pub fn object_key(upload: &MediaUpload) -> String {
    let kind = match upload.kind {
        MediaKind::MaintenanceRequest => "maintenance",
        MediaKind::TenantDocument => "tenant-document",
        MediaKind::InspectionReminder => "inspection",
    };
    format!("properties/{}/{}/{}/{}", upload.property_id, kind, upload.subject_id, upload.object_name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn large_inspection_media_uses_numbered_multipart_parts() {
        let upload = MediaUpload {
            property_id: "building-17".into(),
            subject_id: "inspection-4".into(),
            kind: MediaKind::InspectionReminder,
            object_name: "roof-video.mp4".into(),
            content_type: "video/mp4".into(),
            bytes: 8 * 1024 * 1024 + 1,
        };
        assert_eq!(choose_upload(&upload), UploadDecision::Multipart { part_size: 8 * 1024 * 1024, parts: 2 });
        assert_eq!(object_key(&upload), "properties/building-17/inspection/inspection-4/roof-video.mp4");
    }
}
