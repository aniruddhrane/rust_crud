struct Task{
  id:i32,
  title:String,
  description:String,
  completed:bool,
}

fn main(){
  let task=Task{
     id:1,
     title:String::from("abc"),
     description:String::from("remaining"),
     completed:true,
     task.display()
   };

  impl Task{
   fn display(&self){  //&self is same as self:&Task
   println!("ID:{}",task.id);
   println!("Title:{}",task.title);
   println!("Description:{}",task.description);
   println!("Completed:{}",task.completed);
  }
  
  }

