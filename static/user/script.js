async function loadUser() {
    try {
        const response = await fetch("/me");

        const data = await response.json();

        if (!response.ok) {
            console.log(data.error);
            return;
        }

        document.querySelector("#user-id").textContent = data.id;
        document.querySelector("#user-name").textContent = data.name;
        document.querySelector("#user-email").textContent = data.email;
        document.querySelector("#user-role").textContent = data.role;

    } catch (error) {
        console.error("Ошибка загрузки пользователя:", error);
    }
}


async function loadTasks() {
    try {
        const response = await fetch("/my_tasks");

        const data = await response.json();

        if (!response.ok) {
            console.log(data.error);
            return;
        }

        const tasksList = document.querySelector("#tasks-list");

        tasksList.innerHTML = "";

        for (const task of data.tasks) {

            const taskElement = document.createElement("div");

            taskElement.classList.add("task");


            let statusClass = "";
            let statusText = "";

            if (task.status === "Done") {

                statusClass = "done";
                statusText = "Выполнено";

            } else if (task.status === "InProgress") {

                statusClass = "work";
                statusText = "В работе";

            } else if (task.status === "UnDone") {

                statusClass = "wait";
                statusText = "Ожидает";

            } else {

                statusClass = "wait";
                statusText = "Неизвестно";

            }


            taskElement.innerHTML = `
                <div>

                    <span class="status ${statusClass}">
                        ${statusText}
                    </span>

                    <h3>
                        ${task.name}
                    </h3>

                    <p>
                        ${task.content}
                    </p>

                    <div class="meta">
                        ID ${task.id} · Дедлайн: ${task.deadline}
                    </div>

                </div>
            `;

            tasksList.appendChild(taskElement);
        }

    } catch (error) {
        console.error("Ошибка загрузки задач:", error);
    }
}


const createTaskButton = document.querySelector("#create-task");


createTaskButton.addEventListener("click", async () => {

    const name = document.querySelector("#task-name").value;
    const content = document.querySelector("#task-content").value;
    const status = Number(
        document.querySelector("#task-status").value
    );
    const deadline = document.querySelector("#task-deadline").value;


    // Проверяем заполнение

    if (!name || !content || !deadline) {
        alert("Заполни все поля");
        return;
    }


    try {

        const response = await fetch("/create_task", {

            method: "POST",

            headers: {
                "Content-Type": "application/json"
            },

            body: JSON.stringify({
                name: name,
                content: content,
                status: status,
                deadline: deadline
            })

        });


        const data = await response.json();


        if (!response.ok) {

            alert(data.error || "Не удалось создать задачу");

            return;
        }

        document.querySelector("#task-name").value = "";
        document.querySelector("#task-content").value = "";
        document.querySelector("#task-status").value = "2";
        document.querySelector("#task-deadline").value = "";


        alert("Задача создана");

        loadTasks();


    } catch (error) {

        console.error("Ошибка создания задачи:", error);

        alert("Ошибка соединения с сервером");

    }

});


loadUser();
loadTasks();

const logoutButton = document.querySelector("#logout-button");

logoutButton.addEventListener("click", async () => {

    try {

        await fetch("/logout", {
            method: "POST"
        });

        window.location.href = "/log_in";

    } catch (error) {

        console.error(
            "Ошибка выхода:",
            error
        );
    }
});