trait Notification {
    fn recipient(&self) -> &str;
    fn send(&self, message: &str) -> String;

    fn priority(&self) -> &str {
        "normal"
    }

    fn describe(&self) -> String {
        format!(
            "Notification for {} with {} priority",
            self.recipient(),
            self.priority()
        )
    }
}

struct EmailNotification {
    address: String,
    subject: String,
}

struct SmsNotification {
    phone_number: String,
}

impl Notification for EmailNotification {
    fn recipient(&self) -> &str {
        &self.address
    }

    fn send(&self, message: &str) -> String {
        format!("Email to {} [{}]: {}", self.address, self.subject, message)
    }
}

impl Notification for SmsNotification {
    fn recipient(&self) -> &str {
        &self.phone_number
    }

    fn send(&self, message: &str) -> String {
        format!("SMS to {}: {}", self.phone_number, message)
    }

    fn priority(&self) -> &str {
        "high"
    }
}

fn deliver(notification: &dyn Notification, message: &str) {
    println!("{}", notification.describe());
    println!("{}", notification.send(message));
}

fn main() {
    let email = EmailNotification {
        address: String::from("asha@example.com"),
        subject: String::from("Welcome"),
    };
    let sms = SmsNotification {
        phone_number: String::from("+1-555-0100"),
    };

    let notifications: Vec<Box<dyn Notification>> = vec![Box::new(email), Box::new(sms)];

    for notification in &notifications {
        deliver(notification.as_ref(), "Your account is ready.");
    }
}
