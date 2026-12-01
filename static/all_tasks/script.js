async function loadTasks() {

    try {

        const response = await fetch("/get_all_tasks");

        const data = await response.json();

        if (!response.ok) {
            console.log(data.error);
            return;
        }

        const tasksBody = document.querySelector("#tasks-body");

        tasksBody.innerHTML = "";

        for (const task of data.tasks) {

            const row = document.createElement("tr");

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

            row.innerHTML = `
                <td>${task.id}</td>

                <td>
                    <b>${task.name}</b>
                    <small>${task.content}</small>
                </td>

                <td>
                    ${task.creator.name}
                </td>

                <td>
                    <span class="status ${statusClass}">
                        ${statusText}
                    </span>
                </td>

                <td>
                    ${task.deadline}
                </td>
            `;

            tasksBody.appendChild(row);
        }

    } catch (error) {

        console.error("Ошибка загрузки задач:", error);

    }
}

loadTasks();