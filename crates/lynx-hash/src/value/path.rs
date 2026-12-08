use crate::model::Mapper;

impl Mapper<'_> {
    /// Each part of a path between separators hashed when it is a method,
    /// script or folder name, its extension kept; the separators as written.
    /// In a method or script path (`code`) a name that is also a vendor
    /// word (`Liconic\Labware in.met`) is hashed too.
    pub fn path(&mut self, path: &str, code: bool) -> String {
        let mut out = String::new();
        let mut part = String::new();
        for c in path.chars() {
            if c == '\\' || c == '/' {
                out.push_str(&self.part(&part, code));
                out.push(c);
                part.clear();
            } else {
                part.push(c);
            }
        }
        out.push_str(&self.part(&part, code));
        out
    }

    pub(crate) fn part(&mut self, part: &str, code: bool) -> String {
        self.named(part, code).unwrap_or_else(|| self.words(part))
    }

    /// A file's path in the workspace. Under `Methods/` or `Scripts/`
    /// (`code`) every part is the lab's and is read as a path value is, so
    /// a Run Sub still finds it; elsewhere only a part that is a folder
    /// name changes, and MM4's own files keep theirs (a lab word inside
    /// `DDI.TipType.old.config` stays).
    pub fn entry(&mut self, path: &str, code: bool) -> String {
        if code {
            return self.path(path, true);
        }
        let parts = path
            .split('/')
            .map(|p| self.named(p, false).unwrap_or(p.to_string()));
        parts.collect::<Vec<_>>().join("/")
    }

    /// `part` hashed when it is a file or folder name, its extension kept.
    pub(crate) fn named(&mut self, part: &str, code: bool) -> Option<String> {
        let names = self.names;
        let file = |n: &str| {
            let n = n.to_lowercase();
            names.files.contains(&n) || (code && names.coded.contains(&n))
        };
        if file(part) {
            return Some(self.whole(part).unwrap_or_else(|| self.key.token(part)));
        }
        let (stem, ext) = part.rsplit_once('.').filter(|(stem, _)| file(stem))?;
        let stem = self.whole(stem).unwrap_or_else(|| self.key.token(stem));
        Some(format!("{stem}.{ext}"))
    }
}
