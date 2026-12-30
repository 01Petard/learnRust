use axum::response::sse::Event;
fn main() {
    let _event = Event::default().data("partial token");
    let _done = Event::default().data("[DONE]");
    println!("SSE frame example: data: partial token\n\ndata: [DONE]\n\n");
}
