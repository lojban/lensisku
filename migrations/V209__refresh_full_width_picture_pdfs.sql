-- Keep the last successful PDF available until the new layout has rendered.
UPDATE cached_dictionary_exports SET source_revision = 0 WHERE format = 'pdf';
