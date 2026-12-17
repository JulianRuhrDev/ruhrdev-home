pub struct FoodItem {
    pub name: String,
}

pub trait FoodItemRepository {
    type Error: std::error::Error;

    fn list_food_items(
        &self,
    ) -> impl Future<Output = Result<Vec<FoodItem>, Self::Error>> + Send;
}
