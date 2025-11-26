macro_rules! impl_entity_set_id {
    () => {
        fn set_id(&mut self, id: i64) {
            self.id = id;
        }
    };
}
