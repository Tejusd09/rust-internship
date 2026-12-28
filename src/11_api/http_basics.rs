struct HttpRequest {
    method: &'static str,
    path: &'static str,
    headers: Vec<(&'static str, &'static str)>,
    body: Option<&'static str>,
}

struct HttpResponse {
    status: u16,
    reason: &'static str,
    headers: Vec<(&'static str, &'static str)>,
    body: &'static str,
}

fn print_request(request: &HttpRequest) {
    println!("{} {} HTTP/1.1", request.method, request.path);
    for (name, value) in &request.headers {
        println!("{name}: {value}");
    }
    if let Some(body) = request.body {
        println!();
        println!("{body}");
    }
}

fn print_response(response: &HttpResponse) {
    println!("HTTP/1.1 {} {}", response.status, response.reason);
    for (name, value) in &response.headers {
        println!("{name}: {value}");
    }
    println!();
    println!("{}", response.body);
}

fn main() {
    let request = HttpRequest {
        method: "POST",
        path: "/tasks?notify=true",
        headers: vec![
            ("Host", "127.0.0.1:3010"),
            ("Content-Type", "application/json"),
        ],
        body: Some(r#"{"title":"Learn HTTP"}"#),
    };
    let response = HttpResponse {
        status: 201,
        reason: "Created",
        headers: vec![
            ("Content-Type", "application/json"),
            ("Location", "/tasks/1"),
        ],
        body: r#"{"data":{"message":"Request successful"}}"#,
    };

    println!("Request from client:");
    print_request(&request);
    println!();
    println!("Response from server:");
    print_response(&response);

    println!();
    println!("Common HTTP methods:");
    let methods = [
        ("GET", "Read a resource"),
        ("POST", "Create a resource"),
        ("PUT", "Replace a resource"),
        ("PATCH", "Update part of a resource"),
        ("DELETE", "Remove a resource"),
    ];
    for (method, meaning) in methods {
        println!("{method:<7} {meaning}");
    }

    println!();
    println!("Common HTTP status codes:");
    let status_codes = [
        (200, "OK"),
        (201, "Created"),
        (204, "No Content"),
        (400, "Bad Request"),
        (404, "Not Found"),
        (409, "Conflict"),
        (422, "Unprocessable Entity"),
        (500, "Internal Server Error"),
    ];
    for (code, meaning) in status_codes {
        println!("{code}     {meaning}");
    }
}
