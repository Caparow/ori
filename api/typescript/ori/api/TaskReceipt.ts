import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {Author, Author_JsonCodec, Author_UEBACodec} from './Author'

export class TaskReceipt implements BaboonGeneratedLatest {
    private readonly _project: string;
    private readonly _id: string;
    private readonly _parent: string | undefined;
    private readonly _type: string;
    private readonly _title: string;
    private readonly _status: string;
    private readonly _revision: bigint;
    private readonly _archived: boolean;
    private readonly _disposition: string | undefined;
    private readonly _resolution: string | undefined;
    private readonly _answer: string | undefined;
    private readonly _chosenOption: bigint | undefined;
    private readonly _answerer: Author | undefined;

    constructor(project: string, id: string, parent: string | undefined, type_: string, title: string, status: string, revision: bigint, archived: boolean, disposition: string | undefined, resolution: string | undefined, answer: string | undefined, chosenOption: bigint | undefined, answerer: Author | undefined) {
        this._project = project
        this._id = id
        this._parent = parent
        this._type = type_
        this._title = title
        this._status = status
        this._revision = revision
        this._archived = archived
        this._disposition = disposition
        this._resolution = resolution
        this._answer = answer
        this._chosenOption = chosenOption
        this._answerer = answerer
    }

    public get project(): string {
        return this._project;
    }
    public get id(): string {
        return this._id;
    }
    public get parent(): string | undefined {
        return this._parent;
    }
    public get type_(): string {
        return this._type;
    }
    public get title(): string {
        return this._title;
    }
    public get status(): string {
        return this._status;
    }
    public get revision(): bigint {
        return this._revision;
    }
    public get archived(): boolean {
        return this._archived;
    }
    public get disposition(): string | undefined {
        return this._disposition;
    }
    public get resolution(): string | undefined {
        return this._resolution;
    }
    public get answer(): string | undefined {
        return this._answer;
    }
    public get chosenOption(): bigint | undefined {
        return this._chosenOption;
    }
    public get answerer(): Author | undefined {
        return this._answerer;
    }

    public toJSON(): Record<string, unknown> {
        return {
            project: this._project,
            id: this._id,
            parent: this._parent !== undefined ? this._parent : undefined,
            type: this._type,
            title: this._title,
            status: this._status,
            revision: this._revision,
            archived: this._archived,
            disposition: this._disposition !== undefined ? this._disposition : undefined,
            resolution: this._resolution !== undefined ? this._resolution : undefined,
            answer: this._answer !== undefined ? this._answer : undefined,
            chosenOption: this._chosenOption !== undefined ? this._chosenOption : undefined,
            answerer: this._answerer !== undefined ? this._answerer : undefined
        };
    }

    public with(overrides: {project?: string; id?: string; parent?: string | undefined; type?: string; title?: string; status?: string; revision?: bigint; archived?: boolean; disposition?: string | undefined; resolution?: string | undefined; answer?: string | undefined; chosenOption?: bigint | undefined; answerer?: Author | undefined}): TaskReceipt {
        return new TaskReceipt(
            'project' in overrides ? overrides.project! : this._project,
            'id' in overrides ? overrides.id! : this._id,
            'parent' in overrides ? overrides.parent! : this._parent,
            'type' in overrides ? overrides.type! : this._type,
            'title' in overrides ? overrides.title! : this._title,
            'status' in overrides ? overrides.status! : this._status,
            'revision' in overrides ? overrides.revision! : this._revision,
            'archived' in overrides ? overrides.archived! : this._archived,
            'disposition' in overrides ? overrides.disposition! : this._disposition,
            'resolution' in overrides ? overrides.resolution! : this._resolution,
            'answer' in overrides ? overrides.answer! : this._answer,
            'chosenOption' in overrides ? overrides.chosenOption! : this._chosenOption,
            'answerer' in overrides ? overrides.answerer! : this._answerer
        );
    }

    public static fromPlain(obj: {project: string; id: string; parent: string | undefined; type: string; title: string; status: string; revision: bigint; archived: boolean; disposition: string | undefined; resolution: string | undefined; answer: string | undefined; chosenOption: bigint | undefined; answerer: Author | undefined}): TaskReceipt {
        return new TaskReceipt(
            obj.project,
            obj.id,
            obj.parent,
            obj.type,
            obj.title,
            obj.status,
            obj.revision,
            obj.archived,
            obj.disposition,
            obj.resolution,
            obj.answer,
            obj.chosenOption,
            obj.answerer
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskReceipt.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskReceipt.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskReceipt'
    public baboonTypeIdentifier() {
        return TaskReceipt.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return TaskReceipt.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return TaskReceipt.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return TaskReceipt.BaboonMinReaderVersions
    }
    public static jsonCodec(): TaskReceipt_JsonCodec {
        return TaskReceipt_JsonCodec.instance
    }
    public static binCodec(): TaskReceipt_UEBACodec {
        return TaskReceipt_UEBACodec.instance
    }
}

export class TaskReceipt_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: TaskReceipt): unknown {
        if (this !== TaskReceipt_JsonCodec.lazyInstance.value) {
          return TaskReceipt_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "project": value.project,
            "id": value.id,
            "parent": value.parent === undefined ? null : value.parent,
            "type": value.type_,
            "title": value.title,
            "status": value.status,
            "revision": value.revision.toString(),
            "archived": value.archived,
            "disposition": value.disposition === undefined ? null : value.disposition,
            "resolution": value.resolution === undefined ? null : value.resolution,
            "answer": value.answer === undefined ? null : value.answer,
            "chosenOption": value.chosenOption === undefined ? null : value.chosenOption.toString(),
            "answerer": value.answerer === undefined ? null : Author_JsonCodec.instance.encode(BaboonCodecContext.Default, value.answerer),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): TaskReceipt {
        if (this !== TaskReceipt_JsonCodec .lazyInstance.value) {
            return TaskReceipt_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new TaskReceipt (
            obj["project"] as string,
            obj["id"] as string,
            obj["parent"] === undefined || obj["parent"] === null ? undefined : obj["parent"] === undefined || obj["parent"] === null ? undefined : obj["parent"] as string,
            obj["type"] as string,
            obj["title"] as string,
            obj["status"] as string,
            BaboonInt64.read(obj["revision"], "i64/u64"),
            obj["archived"] as boolean,
            obj["disposition"] === undefined || obj["disposition"] === null ? undefined : obj["disposition"] === undefined || obj["disposition"] === null ? undefined : obj["disposition"] as string,
            obj["resolution"] === undefined || obj["resolution"] === null ? undefined : obj["resolution"] === undefined || obj["resolution"] === null ? undefined : obj["resolution"] as string,
            obj["answer"] === undefined || obj["answer"] === null ? undefined : obj["answer"] === undefined || obj["answer"] === null ? undefined : obj["answer"] as string,
            obj["chosenOption"] === undefined || obj["chosenOption"] === null ? undefined : obj["chosenOption"] === undefined || obj["chosenOption"] === null ? undefined : BaboonInt64.read(obj["chosenOption"], "i64/u64"),
            obj["answerer"] === undefined || obj["answerer"] === null ? undefined : obj["answerer"] === undefined || obj["answerer"] === null ? undefined : Author_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["answerer"]),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskReceipt_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskReceipt_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskReceipt'
    public baboonTypeIdentifier() {
        return TaskReceipt_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TaskReceipt_JsonCodec())
    public static get instance(): TaskReceipt_JsonCodec {
        return TaskReceipt_JsonCodec.lazyInstance.value
    }
}

export class TaskReceipt_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: TaskReceipt, writer: BaboonBinWriter): void {
        if (this !== TaskReceipt_UEBACodec.lazyInstance.value) {
            TaskReceipt_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.project);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.id);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.parent === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.parent);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.type_);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.title);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.status);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.revision);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.archived);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.disposition === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.disposition);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.resolution === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.resolution);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.answer === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.answer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.chosenOption === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.chosenOption);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.answerer === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                Author_UEBACodec.instance.encode(ctx, value.answerer, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.project);
            BinTools.writeString(writer, value.id);
            if (value.parent === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.parent);
            }
            BinTools.writeString(writer, value.type_);
            BinTools.writeString(writer, value.title);
            BinTools.writeString(writer, value.status);
            BinTools.writeI64(writer, value.revision);
            BinTools.writeBool(writer, value.archived);
            if (value.disposition === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.disposition);
            }
            if (value.resolution === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.resolution);
            }
            if (value.answer === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.answer);
            }
            if (value.chosenOption === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.chosenOption);
            }
            if (value.answerer === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                Author_UEBACodec.instance.encode(ctx, value.answerer, writer);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): TaskReceipt {
        if (this !== TaskReceipt_UEBACodec .lazyInstance.value) {
            return TaskReceipt_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 11);
        if (ctx.useIndices && indexCount !== 11) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const project = BinTools.readString(reader);
        const id = BinTools.readString(reader);
        const parent = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const type_ = BinTools.readString(reader);
        const title = BinTools.readString(reader);
        const status = BinTools.readString(reader);
        const revision = BinTools.readI64(reader);
        const archived = BinTools.readBool(reader);
        const disposition = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const resolution = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const answer = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const chosenOption = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const answerer = (BinTools.readByte(reader) === 0 ? undefined : Author_UEBACodec.instance.decode(ctx, reader));
        return new TaskReceipt(
            project,
            id,
            parent,
            type_,
            title,
            status,
            revision,
            archived,
            disposition,
            resolution,
            answer,
            chosenOption,
            answerer,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return TaskReceipt_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return TaskReceipt_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#TaskReceipt'
    public baboonTypeIdentifier() {
        return TaskReceipt_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new TaskReceipt_UEBACodec())
    public static get instance(): TaskReceipt_UEBACodec {
        return TaskReceipt_UEBACodec.lazyInstance.value
    }
}