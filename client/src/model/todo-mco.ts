import { hub } from "dom-native";
import { webDelete, webGet, webPatch, webPost } from "../webc";

export type Todo = {
  id: number;
  title: string;
  status: "Open" | "Closed";
};

export type TodoPatch = Partial<Omit<Todo, "id">>;

class TodoMco {
  async list(): Promise<Todo[]> {
    const data = await webGet("todos");

    return data as Todo[];
  }

  async create(data: TodoPatch): Promise<Todo> {
    if (data.title == null || data.title.trim().length == 0) {
      throw new Error("Cannot create Todo with empty title");
    }

    const newData = await webPost("todos", data);

    hub("dataHub").pub("Todo", "create", newData);

    return newData as Todo;
  }

  async update(id: number, data: TodoPatch): Promise<Todo> {
    const newData = await webPatch(`todos/${id}`, data);

    hub("dataHub").pub("Todo", "update", newData);

    return newData as Todo;
  }

  async delete(id: number): Promise<Todo> {
    const oldData = await webDelete(`todos/${id}`);

    hub("dataHub").pub("Todo", "delete", oldData);

    return oldData as Todo;
  }
}

export const todoMco = new TodoMco();
