async function loadTasks() {

    try {

        const response =
            await fetch("/get_all_tasks");


        const data =
            await response.json();


        if (!response.ok) {

            console.log(data.error);

            return;
        }


        const tasksBody =
            document.querySelector("#tasks-body");

        tasksBody.innerHTML = "";


        for (const task of data.tasks) {

            let statusClass = "";
            let statusText = "";
            let actionButton = "";


            /* Определяем статус */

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


            /* Определяем кнопку */

            if (task.status === "UnDone") {

                actionButton = `
                    <button
                        class="take-task"
                        data-id="${task.id}"
                    >
                        Взять
                    </button>
                `;

            } else if (task.status === "InProgress") {

                actionButton = `
                    <button
                        class="complete-task"
                        data-id="${task.id}"
                    >
                        Выполнено
                    </button>
                `;
            }


            /* Создаём строку */

            const row =
                document.createElement("tr");


            row.innerHTML = `

                <td>
                    ${task.id}
                </td>


                <td>

                    <b>
                        ${task.name}
                    </b>

                    <small>
                        ${task.content}
                    </small>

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


                <td>
                    ${actionButton}
                </td>

            `;


            tasksBody.appendChild(row);


            /* Кнопка "Взять" */

            const takeButton =
                row.querySelector(".take-task");


            if (takeButton) {

                takeButton.addEventListener(
                    "click",
                    async () => {

                        const id =
                            Number(
                                takeButton.dataset.id
                            );


                        try {

                            const response =
                                await fetch(
                                    "/take_task",
                                    {
                                        method: "POST",

                                        headers: {
                                            "Content-Type":
                                                "application/json"
                                        },

                                        body: JSON.stringify({
                                            id: id
                                        })
                                    }
                                );


                            const data =
                                await response.json();


                            if (!response.ok) {

                                alert(
                                    data.error ||
                                    "Не удалось взять задачу"
                                );

                                return;
                            }


                            await loadTasks();

                        } catch (error) {

                            console.error(
                                "Ошибка при взятии задачи:",
                                error
                            );

                            alert(
                                "Ошибка соединения с сервером"
                            );
                        }

                    }
                );
            }


            /* Кнопка "Выполнено" */

            const completeButton =
                row.querySelector(".complete-task");


            if (completeButton) {

                completeButton.addEventListener(
                    "click",
                    async () => {

                        const id =
                            Number(
                                completeButton.dataset.id
                            );


                        try {

                            const response =
                                await fetch(
                                    "/complete_task",
                                    {
                                        method: "POST",

                                        headers: {
                                            "Content-Type":
                                                "application/json"
                                        },

                                        body: JSON.stringify({
                                            id: id
                                        })
                                    }
                                );


                            const data =
                                await response.json();


                            if (!response.ok) {

                                alert(
                                    data.error ||
                                    "Не удалось завершить задачу"
                                );

                                return;
                            }


                            await loadTasks();

                        } catch (error) {

                            console.error(
                                "Ошибка завершения задачи:",
                                error
                            );

                            alert(
                                "Ошибка соединения с сервером"
                            );
                        }

                    }
                );
            }
        }

    } catch (error) {

        console.error(
            "Ошибка загрузки задач:",
            error
        );
    }
}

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