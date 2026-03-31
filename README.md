# BambangShop Publisher App
Tutorial and Example for Advanced Programming 2024 - Faculty of Computer Science, Universitas Indonesia

---

## About this Project
In this repository, we have provided you a REST (REpresentational State Transfer) API project using Rocket web framework.

This project consists of four modules:
1.  `controller`: this module contains handler functions used to receive request and send responses.
    In Model-View-Controller (MVC) pattern, this is the Controller part.
2.  `model`: this module contains structs that serve as data containers.
    In MVC pattern, this is the Model part.
3.  `service`: this module contains structs with business logic methods.
    In MVC pattern, this is also the Model part.
4.  `repository`: this module contains structs that serve as databases and methods to access the databases.
    You can use methods of the struct to get list of objects, or operating an object (create, read, update, delete).

This repository provides a basic functionality that makes BambangShop work: ability to create, read, and delete `Product`s.
This repository already contains a functioning `Product` model, repository, service, and controllers that you can try right away.

As this is an Observer Design Pattern tutorial repository, you need to implement another feature: `Notification`.
This feature will notify creation, promotion, and deletion of a product, to external subscribers that are interested of a certain product type.
The subscribers are another Rocket instances, so the notification will be sent using HTTP POST request to each subscriber's `receive notification` address.

## API Documentations

You can download the Postman Collection JSON here: https://ristek.link/AdvProgWeek7Postman

After you download the Postman Collection, you can try the endpoints inside "BambangShop Publisher" folder.
This Postman collection also contains endpoints that you need to implement later on (the `Notification` feature).

Postman is an installable client that you can use to test web endpoints using HTTP request.
You can also make automated functional testing scripts for REST API projects using this client.
You can install Postman via this website: https://www.postman.com/downloads/

## How to Run in Development Environment
1.  Set up environment variables first by creating `.env` file.
    Here is the example of `.env` file:
    ```bash
    APP_INSTANCE_ROOT_URL="http://localhost:8000"
    ```
    Here are the details of each environment variable:
    | variable              | type   | description                                                |
    |-----------------------|--------|------------------------------------------------------------|
    | APP_INSTANCE_ROOT_URL | string | URL address where this publisher instance can be accessed. |
2.  Use `cargo run` to run this app.
    (You might want to use `cargo check` if you only need to verify your work without running the app.)

## Mandatory Checklists (Publisher)
-   [x] Clone https://gitlab.com/ichlaffterlalu/bambangshop to a new repository.
-   **STAGE 1: Implement models and repositories**
    -   [x] Commit: `Create Subscriber model struct.`
    -   [x] Commit: `Create Notification model struct.`
    -   [x] Commit: `Create Subscriber database and Subscriber repository struct skeleton.`
    -   [x] Commit: `Implement add function in Subscriber repository.`
    -   [x] Commit: `Implement list_all function in Subscriber repository.`
    -   [x] Commit: `Implement delete function in Subscriber repository.`
    -   [x] Write answers of your learning module's "Reflection Publisher-1" questions in this README.
-   **STAGE 2: Implement services and controllers**
    -   [x] Commit: `Create Notification service struct skeleton.`
    -   [x] Commit: `Implement subscribe function in Notification service.`
    -   [x] Commit: `Implement subscribe function in Notification controller.`
    -   [x] Commit: `Implement unsubscribe function in Notification service.`
    -   [x] Commit: `Implement unsubscribe function in Notification controller.`
    -   [x] Write answers of your learning module's "Reflection Publisher-2" questions in this README.
-   **STAGE 3: Implement notification mechanism**
    -   [x] Commit: `Implement update method in Subscriber model to send notification HTTP requests.`
    -   [x] Commit: `Implement notify function in Notification service to notify each Subscriber.`
    -   [x] Commit: `Implement publish function in Program service and Program controller.`
    -   [x] Commit: `Edit Product service methods to call notify after create/delete.`
    -   [x] Write answers of your learning module's "Reflection Publisher-3" questions in this README.

## Your Reflections
This is the place for you to write reflections:

### Mandatory (Publisher) Reflections

#### Reflection Publisher-1

1. In the classic Observer pattern, `Subscriber` is often modeled as an interface because the publisher should be able to notify many different observer implementations through the same contract. In this BambangShop case, a single `Subscriber` struct is enough for now because every subscriber is represented by the same data shape, which is basically just a target URL and name. We are not yet dealing with multiple subscriber behaviors inside the application, so introducing a Rust trait at this stage would add abstraction without clear benefit. A trait would become more useful if we later needed several kinds of subscribers with different update behavior.

2. Because `id` in `Program` and `url` in `Subscriber` are intended to be unique, using a map is more appropriate than using a `Vec`. A `Vec` can still store the data, but uniqueness would need to be checked manually by scanning the whole list each time we insert, update, or delete an item. With a map such as `DashMap`, the unique key is part of the structure itself, so lookup, replacement, and deletion are more direct and better match the requirement. In other words, a `Vec` is possible, but a map is the more suitable data structure for this use case.

3. We still need `DashMap` or another thread-safe shared-state mechanism; Singleton alone is not enough. Singleton only answers the question of how many instances of the data store exist, usually one, but it does not automatically make access to that instance safe in a concurrent program. Since this Rust web application can handle multiple requests at the same time, access to the subscriber list must be synchronized. `DashMap` helps solve that concurrency problem. So, Singleton and thread safety are different concerns: Singleton controls instance uniqueness, while `DashMap` provides safe concurrent access.

#### Reflection Publisher-2

1. We need to separate `Service` and `Repository` from the Model because each part has a different responsibility. The model should represent the domain object and its core rules, but persistence logic and use-case orchestration are different concerns. A repository focuses on how data is stored and retrieved, while a service coordinates business flows such as subscribing, unsubscribing, or publishing notifications. This separation follows the Single Responsibility Principle because each module has one clear reason to change. It also supports separation of concerns and makes the code easier to test: model logic can be tested without database details, and service logic can be tested by mocking the repository. In short, splitting them makes the codebase more modular, easier to maintain, and less tightly coupled.

2. If we only used the Model, each model would slowly become "too smart" and handle its own data access, validation, and communication with other models. For example, `Program` might need to know how to find subscribers, build notifications, and store changes. `Subscriber` might need to know how to register itself, remove itself, and maybe even understand notification formats. `Notification` might need to know where subscriber data comes from and when a program event should trigger delivery. As these interactions grow, the models become highly dependent on one another, and a small change in one flow can force changes in multiple models. That would increase coupling, make unit tests harder to isolate, and produce bulky model files that are harder to understand. Instead of having focused domain objects, we would end up with models that mix storage, workflow, and coordination logic all in one place.

3. Yes, I explored Postman more while working on this project, and it is very helpful for testing REST APIs like BambangShop. Postman helps me send HTTP requests quickly without writing a separate client, so I can verify routes such as subscribe, unsubscribe, create product, and list product more efficiently. It is also useful for checking request bodies, headers, status codes, and returned JSON, which makes debugging much faster when an endpoint does not behave as expected. Features I find especially helpful are Collections for organizing endpoint tests, Environment Variables for switching base URLs easily, and the request history for repeating tests during development. I am also interested in the automated test scripts feature because it can help turn manual API checks into repeatable regression tests for future group projects. For larger software engineering projects, Postman looks useful not only for debugging but also for documenting APIs and helping teammates understand how to call each endpoint correctly.

#### Reflection Publisher-3

1. In this tutorial, we use the Push model of the Observer Pattern. The publisher actively sends notification data to each subscriber through an HTTP POST request whenever an event happens, such as product creation, deletion, or promotion. The subscriber does not need to ask the publisher whether something changed, because the publisher already pushes the payload directly.

2. If we used the Pull model instead, the main advantage would be a lighter notification message because the publisher could send only a simple signal that something changed, and each subscriber could decide when to request the full product data. That can make the publisher a bit simpler and give subscribers more control over what data they want to fetch. However, for this tutorial case, Pull would also introduce extra complexity because every subscriber would need to make another request back to the publisher after receiving the update signal. That means more network calls, more coordination, and more dependency on the publisher staying available for follow-up reads. In contrast, Push fits this project better because the notification payload is small and the publisher can immediately send all important information in one request.

3. If we did not use multi-threading in the notification process, the publisher would notify subscribers one by one in a blocking sequence. As a result, if one subscriber is slow, unreachable, or takes a long time to respond, the whole notification flow would be delayed. This could also slow down user-facing operations such as creating, deleting, or publishing a product, because the request handler would wait for each subscriber notification to finish before returning a response. In the worst case, one problematic subscriber could reduce the responsiveness of the entire application. By using multi-threading, notifications can be sent concurrently, so one slow subscriber does not hold back the others or significantly delay the main process.
