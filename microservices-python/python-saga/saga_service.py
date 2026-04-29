import logging
from typing import Callable, Awaitable
from repository import Repository
from models import Order, OutboxEvent, OrderStatus

logger = logging.getLogger(__name__)


class SagaStep:
    def __init__(self, name: str, action: Callable, compensation: Callable):
        self.name = name
        self.action = action
        self.compensation = compensation


class SagaService:
    def __init__(self, repository: Repository):
        self.repository = repository
        self._steps: list[SagaStep] = []

    def add_step(self, name: str, action: Callable, compensation: Callable):
        self._steps.append(SagaStep(name, action, compensation))

    async def execute(self, order: Order) -> Order:
        completed_steps: list[int] = []

        try:
            for i, step in enumerate(self._steps):
                logger.info(f"Saga step {i+1}/{len(self._steps)}: {step.name}")
                await step.action(order)
                completed_steps.append(i)

                status_map = {0: OrderStatus.PROCESSING, 1: OrderStatus.PROCESSING, 2: OrderStatus.COMPLETED}
                if i in status_map:
                    await self.repository.update_order_status(order.id, status_map[i])

            logger.info(f"Saga completed for order {order.id}")
            return order

        except Exception as e:
            logger.error(f"Saga failed at step: {e}")
            await self._compensate(order, completed_steps)
            await self.repository.update_order_status(order.id, OrderStatus.COMPENSATED)
            return order

    async def _compensate(self, order: Order, completed_steps: list[int]):
        await self.repository.update_order_status(order.id, OrderStatus.COMPENSATING)

        for i in reversed(completed_steps):
            step = self._steps[i]
            try:
                logger.info(f"Compensating step: {step.name}")
                await step.compensation(order)
            except Exception as e:
                logger.error(f"Compensation failed for step {step.name}: {e}")
